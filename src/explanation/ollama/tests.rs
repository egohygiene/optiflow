use super::*;
pub(super) fn configuration() -> Configuration {
    let sha = "a".repeat(64);
    let template =
        "Return cited review suggestions and questions from only the supplied facts.".to_string();
    let mut profile = Profile {
        schema: runtime::PROFILE_SCHEMA.into(),
        fingerprint: Digest::blake3(b""),
        provider_id: "optiflow.local-ollama-sdk-v1".into(),
        model_id: format!("selected:tag/sha256:{sha}"),
        runtime_revision: "ollama/0.12.3/ctx8192/out512".into(),
        template_fingerprint: Digest::blake3(template.as_bytes()),
        template,
        output_schema_digest: Digest::blake3(include_bytes!(
            "../../../schemas/explanation-candidate-v1.schema.json"
        )),
        backend: "local_process_sdk_v1".into(),
        local_only: true,
    };
    profile.fingerprint = fingerprint(&profile).unwrap();
    Configuration {
        enabled: true,
        profile,
        deployment: Deployment {
            endpoint: "127.0.0.1:11434".parse().unwrap(),
            runtime_version: "0.12.3".into(),
            model_name: "selected:tag".into(),
            model_sha256: sha,
            service_egress_disabled_declared: true,
            context_tokens: 8192,
            output_tokens: 512,
        },
    }
}
#[test]
fn local_configuration_binds_model_digest_runtime_and_literal_loopback() {
    let c = configuration();
    c.validate().unwrap();
    let mut changed = c.clone();
    changed.deployment.model_sha256 = "b".repeat(64);
    assert!(changed.validate().is_err());
    changed = c.clone();
    changed.deployment.runtime_version = "next".into();
    assert!(changed.validate().is_err());
    changed = c;
    changed.deployment.endpoint = "192.0.2.1:11434".parse().unwrap();
    assert!(changed.validate().is_err());
}
#[test]
fn private_local_configuration_accepts_no_credentials_or_fallback() {
    let c = configuration();
    for field in ["api_key", "remote_fallback", "environment"] {
        let mut raw = serde_json::to_value(&c).unwrap();
        raw[field] = serde_json::json!("not allowed");
        assert!(contracts::validate(Contract::ExplanationOllamaConfig, &raw).is_err());
    }
}
#[test]
fn request_allowlist_refuses_model_install_and_remote_socket_before_connect() {
    let deadline = Instant::now() + Duration::from_secs(1);
    assert!(
        http::request(
            "127.0.0.1:9".parse().unwrap(),
            "POST",
            "/api/pull",
            b"{}",
            1024,
            deadline,
            &|| false
        )
        .is_err()
    );
    assert!(
        http::request(
            "192.0.2.1:9".parse().unwrap(),
            "GET",
            "/api/version",
            b"",
            1024,
            deadline,
            &|| false
        )
        .is_err()
    );
}
#[test]
fn cancelled_local_request_never_connects() {
    assert!(
        http::request(
            "127.0.0.1:9".parse().unwrap(),
            "GET",
            "/api/version",
            b"",
            1024,
            Instant::now() + Duration::from_secs(1),
            &|| true
        )
        .is_err()
    );
}
fn server(reply: &'static [u8]) -> (std::net::SocketAddr, std::thread::JoinHandle<()>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        use std::io::{Read, Write};
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut header = Vec::new();
        while !header.ends_with(b"\r\n\r\n") {
            let mut b = [0];
            stream.read_exact(&mut b).unwrap();
            header.push(b[0]);
            assert!(header.len() <= 4096);
        }
        stream.write_all(reply).unwrap();
    });
    (addr, handle)
}
#[test]
fn bounded_chunked_local_json_is_accepted_without_content_length() {
    let (addr,handle)=server(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n");
    let data = http::request(
        addr,
        "GET",
        "/api/version",
        b"",
        16,
        Instant::now() + Duration::from_secs(3),
        &|| false,
    )
    .unwrap();
    assert_eq!(data, b"{}");
    handle.join().unwrap();
}
#[test]
fn ambiguous_response_framing_is_refused() {
    let (addr,handle)=server(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nContent-Length: 2\r\n\r\n{}");
    assert!(
        http::request(
            addr,
            "GET",
            "/api/version",
            b"",
            16,
            Instant::now() + Duration::from_secs(3),
            &|| false
        )
        .is_err()
    );
    handle.join().unwrap();
}
#[test]
fn local_http_body_limit_refuses_larger_declared_response() {
    let (addr, handle) =
        server(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 999\r\n\r\n");
    assert!(
        http::request(
            addr,
            "GET",
            "/api/version",
            b"",
            16,
            Instant::now() + Duration::from_secs(3),
            &|| false
        )
        .is_err()
    );
    handle.join().unwrap();
}
#[cfg(unix)]
fn setup_fixture() -> (tempfile::TempDir, setup::Request, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir().canonicalize().unwrap())
        .unwrap();
    let root = temp.path();
    let binary = root.join("inert-provider");
    std::fs::write(&binary, b"inert bytes; never executed").unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).unwrap();
    let work = root.join("work");
    let output = root.join("output");
    for p in [&work, &output] {
        std::fs::create_dir(p).unwrap();
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let c = configuration();
    let r = setup::Request {
        schema: "optiflow.local-explanation-setup-request.v1".into(),
        enabled: false,
        executable: binary,
        working_directory: work,
        deployment: c.deployment,
        template: c.profile.template,
    };
    (temp, r, output)
}
#[cfg(unix)]
#[test]
fn local_setup_writes_disabled_reviewable_sdk_bundle_without_network_or_process() {
    let (_temp, r, out) = setup_fixture();
    let report = setup::write(&r, &out, &crate::signals::SignalState::default()).unwrap();
    assert!(
        !report.enabled && !report.process_invocation_observed && !report.model_execution_qualified
    );
    let catalog =
        ExtensionCatalog::load(&[out.join("manifest.json")], &[out.join("lock.json")]).unwrap();
    assert!(!catalog.extensions()[0].lock().enabled);
    assert_eq!(
        catalog.extensions()[0].manifest().capabilities[0]
            .locality
            .network_hosts,
        vec!["127.0.0.1:11434"]
    );
    assert!(
        !catalog.extensions()[0].manifest().capabilities[0]
            .locality
            .local_only
    );
}
#[cfg(unix)]
#[test]
fn setup_inspection_rejects_changed_executable_even_when_model_profile_is_unchanged() {
    let (_temp, r, out) = setup_fixture();
    setup::write(&r, &out, &crate::signals::SignalState::default()).unwrap();
    std::fs::write(&r.executable, b"changed inert executable").unwrap();
    assert!(setup::inspect(&out, &crate::signals::SignalState::default()).is_err());
}
#[cfg(unix)]
#[test]
fn setup_refuses_nonempty_output_without_replacing_any_record() {
    let (_temp, r, out) = setup_fixture();
    std::fs::write(out.join("keep.json"), b"preserve").unwrap();
    assert!(setup::write(&r, &out, &crate::signals::SignalState::default()).is_err());
    assert_eq!(std::fs::read(out.join("keep.json")).unwrap(), b"preserve");
}
#[test]
fn setup_cli_requires_explicit_request_and_private_output() {
    use clap::Parser;
    assert!(
        crate::cli::Cli::try_parse_from([
            "optiflow",
            "explain",
            "setup-local",
            "--request",
            "r.json"
        ])
        .is_err()
    );
    assert!(
        crate::cli::Cli::try_parse_from([
            "optiflow",
            "explain",
            "setup-local",
            "--request",
            "r.json",
            "--output-directory",
            "/private/setup",
            "--download-model"
        ])
        .is_err()
    );
}

#[test]
fn changed_generation_limits_invalidate_the_declared_profile() {
    let original = configuration();
    let mut changed = original.clone();
    changed.deployment.context_tokens += 1;
    assert!(changed.validate().is_err());
    changed.profile.runtime_revision = changed.deployment.profile_runtime_revision();
    changed.profile.fingerprint = Digest::blake3(b"");
    changed.profile.fingerprint = fingerprint(&changed.profile).unwrap();
    changed.validate().unwrap();
    assert_ne!(changed.profile.fingerprint, original.profile.fingerprint);
    let mut changed = original;
    changed.deployment.output_tokens += 1;
    assert!(changed.validate().is_err());
}

#[cfg(unix)]
#[test]
fn permitted_invocation_gate_does_not_enable_disabled_operator_configuration() {
    let (_temporary, request, output) = setup_fixture();
    assert!(!request.enabled);
    let prepared = setup::prepare(&request, &crate::signals::SignalState::default()).unwrap();
    setup::write(&request, &output, &crate::signals::SignalState::default()).unwrap();
    let catalog = ExtensionCatalog::load(&[output.join("manifest.json")],
        &[output.join("lock.json")]).unwrap();
    let selected = crate::configuration::explanation::State::default();
    assert!(selected.enabled);
    let invocation = super::availability_tests::invocation(&configuration());
    let packet: Packet = serde_json::from_value(invocation.input_evidence[0].value.clone()).unwrap();
    assert!(crate::explanation::runtime::prepare_invocation(&catalog.extensions()[0], &prepared.profile,
        &packet, &|| false).unwrap().is_none());

    // Independently retain lock authority even when its configuration permits AI.
    let mut lock = prepared.lock.clone();
    let configured = lock.configurations.get_mut(CONFIG_SCHEMA).unwrap();
    configured.values["enabled"] = serde_json::json!(true);
    configured.fingerprint = fingerprint(&configured.values).unwrap();
    let lock_only = _temporary.path().join("disabled-lock-only.json");
    std::fs::write(&lock_only, serde_json::to_vec(&lock).unwrap()).unwrap();
    let catalog = ExtensionCatalog::load(&[output.join("manifest.json")], &[lock_only]).unwrap();
    assert!(!catalog.extensions()[0].lock().enabled);
    let error = crate::explanation::runtime::prepare_invocation(&catalog.extensions()[0], &prepared.profile,
        &packet, &|| false).unwrap_err();
    assert_eq!(error.to_string(),
        "explicit trusted local process and subprocess-only grants required; no fallbacks");

    // The matching enabled fixture must prepare successfully without execution.
    lock.enabled = true;
    lock.grants_digest = lock.expected_grants_digest().unwrap();
    let permitted_lock = _temporary.path().join("enabled-lock-only.json");
    std::fs::write(&permitted_lock, serde_json::to_vec(&lock).unwrap()).unwrap();
    let catalog = ExtensionCatalog::load(&[output.join("manifest.json")], &[permitted_lock]).unwrap();
    assert!(crate::explanation::runtime::prepare_invocation(&catalog.extensions()[0], &prepared.profile,
        &packet, &|| false).unwrap().is_some());
}


#[cfg(unix)]
#[test]
fn setup_limit_resolution_rebinds_fresh_profiles_and_locks_without_live_override() {
    use std::os::unix::fs::PermissionsExt;
    use crate::configuration::{explanation::{GenerationLimits, State, resolve_setup}, PolicySourceKind};
    let (temporary, mut original, old_root) = setup_fixture();
    original.enabled = true;
    let signals = crate::signals::SignalState::default();
    let old_prepared = setup::prepare(&original, &signals).unwrap();
    setup::write(&original, &old_root, &signals).unwrap();
    let mut selection = serde_json::to_value(&original).unwrap();
    selection["schema"] = serde_json::json!("optiflow.local-explanation-setup-selection.v1");
    selection["deployment"].as_object_mut().unwrap().remove("context_tokens");
    selection["deployment"].as_object_mut().unwrap().remove("output_tokens");
    let mut selected = State::default();
    selected.enabled = false; // Invoke veto does not rewrite setup input/SDK grants.
    selected.setup_limits.apply(&GenerationLimits {
        context_tokens: Some(16_384), output_tokens: Some(256),
    }, PolicySourceKind::ExplicitConfiguration, "fixture").unwrap();
    let resolved = resolve_setup(&serde_json::to_vec(&selection).unwrap(),
        &selected, &GenerationLimits::default()).unwrap();
    assert!(resolved.request.enabled);
    let fresh = setup::prepare(&resolved.request, &signals).unwrap();
    assert_ne!(fresh.profile.fingerprint, old_prepared.profile.fingerprint);
    assert_ne!(fingerprint(&fresh.configuration).unwrap(), fingerprint(&old_prepared.configuration).unwrap());
    assert_ne!(fresh.lock.configurations[CONFIG_SCHEMA].fingerprint,
        old_prepared.lock.configurations[CONFIG_SCHEMA].fingerprint);
    assert_eq!(fresh.manifest.requested_effects, old_prepared.manifest.requested_effects);
    assert_eq!(fresh.lock.granted_effects, old_prepared.lock.granted_effects);
    let packet_invocation = super::availability_tests::invocation(&configuration());
    let packet: Packet = serde_json::from_value(packet_invocation.input_evidence[0].value.clone()).unwrap();
    let old_catalog = ExtensionCatalog::load(&[old_root.join("manifest.json")],
        &[old_root.join("lock.json")]).unwrap();
    assert!(crate::explanation::runtime::prepare_invocation(&old_catalog.extensions()[0], &fresh.profile,
        &packet, &|| false).is_err());
    let new_root = temporary.path().join("new-resolved-setup");
    std::fs::create_dir(&new_root).unwrap();
    std::fs::set_permissions(&new_root, std::fs::Permissions::from_mode(0o700)).unwrap();
    setup::write(&resolved.request, &new_root, &signals).unwrap();
    let new_catalog = ExtensionCatalog::load(&[new_root.join("manifest.json")],
        &[new_root.join("lock.json")]).unwrap();
    assert!(crate::explanation::runtime::prepare_invocation(&new_catalog.extensions()[0], &fresh.profile,
        &packet, &|| false).unwrap().is_some());
    // The old marker remains bound to its original complete request.
    setup::inspect(&old_root, &signals).unwrap();
}

#[cfg(unix)]
#[test]
fn optimization_setup_is_fresh_versioned_and_cannot_reuse_a_v1_manifest() {
    let (_temp,mut request,out)=setup_fixture();
    request.enabled=true;
    let signals=crate::signals::SignalState::default();
    let legacy=setup::prepare(&request,&signals).unwrap();
    let explicit_v1=setup::prepare_for_packet(&request,PACKET_SCHEMA,&signals).unwrap();
    assert_eq!(serde_json::to_vec(&legacy.manifest).unwrap(),serde_json::to_vec(&explicit_v1.manifest).unwrap());
    assert_eq!(serde_json::to_vec(&legacy.lock).unwrap(),serde_json::to_vec(&explicit_v1.lock).unwrap());
    let report=setup::write_for_packet(&request,&out,crate::explanation::optimization::PACKET_SCHEMA,&signals).unwrap();
    assert_eq!(report.schema,"optiflow.local-explanation-setup-report.v2");
    assert!(!report.process_invocation_observed && !report.model_execution_qualified);
    let catalog=ExtensionCatalog::load(&[out.join("manifest.json")],&[out.join("lock.json")]).unwrap();
    let prepared=setup::prepare_for_packet(&request,crate::explanation::optimization::PACKET_SCHEMA,&signals).unwrap();
    assert_eq!(prepared.manifest.capabilities[0].accepts,vec![crate::explanation::optimization::PACKET_SCHEMA.to_owned()]);
    assert_ne!(prepared.lock.manifest_digest,legacy.lock.manifest_digest);
    let packet=crate::explanation::optimization::test_packet();
    let invocation=crate::explanation::runtime::prepare_invocation(&catalog.extensions()[0],&prepared.profile,&packet,&||false).unwrap().unwrap();
    assert_eq!(invocation.input_artifacts[0].schema,crate::explanation::optimization::PACKET_SCHEMA);
    let old_out=out.parent().unwrap().join("legacy-output");
    std::fs::create_dir(&old_out).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&old_out,std::fs::Permissions::from_mode(0o700)).unwrap();
    setup::write(&request,&old_out,&signals).unwrap();
    let old=ExtensionCatalog::load(&[old_out.join("manifest.json")],&[old_out.join("lock.json")]).unwrap();
    assert!(crate::explanation::runtime::prepare_invocation(&old.extensions()[0],&legacy.profile,&packet,&||false).is_err());
    assert_eq!(setup::inspect(&out,&signals).unwrap().schema,report.schema);
}
#[cfg(unix)]
#[test]
fn unknown_packet_version_does_not_create_setup_members() {
    let (_temp,request,out)=setup_fixture();
    assert!(setup::write_for_packet(&request,&out,"unrecognized",&crate::signals::SignalState::default()).is_err());
    assert_eq!(std::fs::read_dir(&out).unwrap().count(),0);
}

#[test]
fn every_sdk_result_reserves_its_actual_wire_newline() {
    let invocation=super::availability_tests::invocation(&configuration());
    let mut result=base_result(&invocation);
    result.diagnostics.push(ExtensionDiagnostic {code:"synthetic".into(),message:"Review Grüße — 雪".into(),retryable:false});
    let encoded=serde_json::to_vec(&result).unwrap();
    assert!(encoded.len()>String::from_utf8(encoded.clone()).unwrap().chars().count());
    assert!(finish_result(result.clone(),encoded.len() as u64).is_err());
    assert!(finish_result(result,encoded.len() as u64+1).is_ok());
}
#[test]
fn disabled_configuration_also_obeys_the_locked_output_budget_without_contact() {
    let mut configuration=configuration();configuration.enabled=false;
    let mut invocation=super::availability_tests::invocation(&configuration);
    invocation.limits.max_stdout_bytes=1;
    assert!(execute(&serde_json::to_vec(&invocation).unwrap(),&||false).is_err());
    invocation.limits.max_stdout_bytes=131_072;
    let result=execute(&serde_json::to_vec(&invocation).unwrap(),&||false).unwrap();
    assert_eq!(result.outcome,ExtensionOutcome::Unavailable);
    assert_eq!(result.diagnostics[0].code,"ai_disabled");
    assert!(result.observed_effects.is_empty()&&result.reports.is_empty());
}

#[cfg(unix)]
#[test]
fn artifact_setup_binds_fresh_v3_capability_and_rejects_marker_downgrade(){
    let(_temp,request,out)=setup_fixture();
    let signal=crate::signals::SignalState::default();
    let report=setup::write_for_packet(&request,&out,crate::explanation::artifact::PACKET_SCHEMA,&signal).unwrap();
    assert_eq!(report.schema,"optiflow.local-explanation-setup-report.v3");
    assert!(!report.process_invocation_observed && !report.model_execution_qualified);
    let catalog=ExtensionCatalog::load(&[out.join("manifest.json")],&[out.join("lock.json")]).unwrap();
    let cap=&catalog.extensions()[0].manifest().capabilities[0];
    assert_eq!(cap.capability_version,"3.0.0");
    assert_eq!(cap.accepts,vec![crate::explanation::artifact::PACKET_SCHEMA.to_string()]);
    let mut marker:serde_json::Value=serde_json::from_slice(&std::fs::read(out.join("setup.json")).unwrap()).unwrap();
    marker["schema"]=serde_json::json!("optiflow.local-explanation-setup-report.v2");
    std::fs::write(out.join("setup.json"),serde_json::to_vec(&marker).unwrap()).unwrap();
    assert!(setup::inspect(&out,&signal).is_err());
}
