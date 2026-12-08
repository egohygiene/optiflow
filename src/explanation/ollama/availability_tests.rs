//! Authored synthetic controls. No model service, model, download or paid call.
use super::*;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use std::thread::JoinHandle;

pub(super) fn invocation(config: &Configuration) -> ExtensionInvocationV1 {
    let mut packet = Packet {
        schema: PACKET_SCHEMA.into(), packet_fingerprint: Digest::blake3(b""),
        sources: vec![SourceIdentity { record_id: "report".into(),
            schema_version: crate::domain::REPORT_SCHEMA_VERSION.into(),
            digest: Digest::blake3(b"synthetic"), byte_count: 9 }],
        facts: vec![Fact { fact_id: "recorded_files".into(), record_id: "report".into(),
            recorded_value: 0 }],
        omissions: crate::explanation::omissions(),
        source_freshness: "pinned_report_bytes_only; current_collection_not_observed".into(),
        physical_space_reclaimed: false, mutation_authority: false,
    };
    packet.packet_fingerprint = crate::explanation::packet_fingerprint(&packet).unwrap();
    packet.validate().unwrap();
    let value = serde_json::to_value(packet).unwrap();
    let values = serde_json::to_value(config).unwrap();
    ExtensionInvocationV1 {
        schema: EXTENSION_INVOCATION_SCHEMA.into(), invocation_id: uuid::Uuid::now_v7().to_string(),
        extension: ExtensionIdentity { extension_id: "optiflow.local-ollama-sdk-v1".into(),
            version: "1.0.0".into(), manifest_digest: Digest::blake3(b"manifest") },
        capability_id: "optiflow/report/evidence-explanation-runtime".into(),
        capability_kind: CapabilityKind::ReportProvider,
        input_artifacts: vec![ImmutableArtifactReference { artifact_id: "normalized-records".into(),
            schema: PACKET_SCHEMA.into(), content_digest: fingerprint(&value).unwrap() }],
        input_evidence: vec![EvidenceContribution { evidence_id: "normalized-records".into(),
            schema: PACKET_SCHEMA.into(), fingerprint: fingerprint(&value).unwrap(), value }],
        configuration: InvocationConfiguration { schema_id: CONFIG_SCHEMA.into(),
            fingerprint: fingerprint(&values).unwrap(), values },
        authorization: AuthorizationEvidence { lock_id: "synthetic-local-lock".into(),
            lock_digest: Digest::blake3(b"lock"), grants_digest: Digest::blake3(b"grants"),
            granted_effects: BTreeSet::from([ExtensionEffect::Subprocess, ExtensionEffect::Network]) },
        limits: ProcessLimits { timeout_ms: 1000, max_stdin_bytes: 131_072,
            max_stdout_bytes: 131_072, max_stderr_bytes: 4096 },
        cancellation_id: uuid::Uuid::now_v7().to_string(),
        checkpoint_references: vec![], lifecycle_event: None,
    }
}
struct Service {
    endpoint: SocketAddr,
    paths: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}
impl Service {
    fn new(version: String, tags: String, chat: String) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let paths = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let observed = Arc::clone(&paths);
        let stopping = Arc::clone(&stop);
        let handle = std::thread::spawn(move || {
            while !stopping.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                        stream.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
                        let mut header = Vec::new();
                        while !header.ends_with(b"\r\n\r\n") {
                            let mut byte = [0];
                            stream.read_exact(&mut byte).unwrap();
                            header.push(byte[0]);
                            assert!(header.len() <= 16_384);
                        }
                        let text = std::str::from_utf8(&header).unwrap();
                        let path = text.split_whitespace().nth(1).unwrap().to_string();
                        let length: usize = text.lines().find_map(|line|
                            line.strip_prefix("Content-Length: ")).unwrap().parse().unwrap();
                        assert!(length <= 131_072);
                        let mut body = vec![0; length];
                        stream.read_exact(&mut body).unwrap();
                        observed.lock().unwrap().push(path.clone());
                        let response = match path.as_str() {
                            "/api/version" => &version, "/api/tags" => &tags,
                            "/api/chat" => &chat, _ => panic!("unexpected request"),
                        };
                        let header = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n", response.len());
                        // The client may cancel after a request was observed.
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(response.as_bytes());
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock =>
                        std::thread::sleep(Duration::from_millis(2)),
                    Err(error) => panic!("synthetic listener: {error}"),
                }
            }
        });
        Self { endpoint, paths, stop, handle: Some(handle) }
    }
    fn paths(&self) -> Vec<String> { self.paths.lock().unwrap().clone() }
}
impl Drop for Service {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() { handle.join().unwrap(); }
    }
}
fn result(config: &Configuration, cancel: &impl Fn() -> bool) -> ExtensionResultV1 {
    let inv = invocation(config);
    execute(&serde_json::to_vec(&inv).unwrap(), cancel).unwrap()
}
fn assert_refused(result: &ExtensionResultV1, reason: Failure) {
    assert_eq!(availability::Failure::from_result(result), Some(reason));
    contracts::validate(Contract::ExtensionResult, result).unwrap();
    assert!(result.reports.is_empty() && result.evidence.is_empty()
        && result.plan_operations.is_empty() && result.observed_effects.is_empty());
    let public = serde_json::to_string(result).unwrap();
    assert!(!public.contains("PRIVATE-SERVICE-BODY") && !public.contains("127.0.0.1"));
}
#[test]
fn preflight_reasons_are_distinct_redacted_and_send_no_chat() {
    for (version, tags, expected, paths) in [
        (r#"{"version":"0.12.3"}"#.to_string(), r#"{"models":[]}"#.to_string(),
            Failure::ModelMissing, vec!["/api/version", "/api/tags"]),
        (r#"{"version":"0.12.3"}"#.to_string(),
            format!(r#"{{"models":[{{"name":"selected:tag","digest":"{}"}}]}}"#, "b".repeat(64)),
            Failure::ModelChanged, vec!["/api/version", "/api/tags"]),
        (r#"{"version":"changed"}"#.to_string(), "{}".into(),
            Failure::RuntimeChanged, vec!["/api/version"]),
        (r#"{"version":"0.12.3"}"#.to_string(), "PRIVATE-SERVICE-BODY".into(),
            Failure::ProtocolInvalid, vec!["/api/version", "/api/tags"]),
    ] {
        let service = Service::new(version, tags, "PRIVATE-SERVICE-BODY".into());
        let mut config = super::tests::configuration();
        config.deployment.endpoint = service.endpoint;
        assert_refused(&result(&config, &|| false), expected);
        assert_eq!(service.paths(), paths);
        assert!(!service.paths().iter().any(|path| path == "/api/chat"));
    }
}
#[test]
fn refusal_after_generation_does_not_mean_no_chat_occurred() {
    let service = Service::new(r#"{"version":"0.12.3"}"#.into(),
        format!(r#"{{"models":[{{"name":"selected:tag","digest":"{}"}}]}}"#, "a".repeat(64)),
        "PRIVATE-SERVICE-BODY".into());
    let mut config = super::tests::configuration();
    config.deployment.endpoint = service.endpoint;
    assert_refused(&result(&config, &|| false), Failure::ResponseInvalid);
    assert_eq!(service.paths(), ["/api/version", "/api/tags", "/api/chat"]);
}
#[test]
fn unavailable_cancelled_and_disabled_keep_separate_meanings() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut config = super::tests::configuration();
    config.deployment.endpoint = listener.local_addr().unwrap();
    drop(listener);
    assert_refused(&result(&config, &|| false), Failure::ServiceUnavailable);
    let checks = std::sync::atomic::AtomicUsize::new(0);
    let error = http::request(config.deployment.endpoint, "GET", "/api/version", b"", 4096,
        Instant::now() + Duration::from_secs(1),
        &|| checks.fetch_add(1, Ordering::SeqCst) > 0).unwrap_err();
    assert_eq!(error.downcast_ref::<Failure>(), Some(&Failure::Cancelled));

    let service = Service::new("PRIVATE-SERVICE-BODY".into(), "{}".into(), "{}".into());
    config.deployment.endpoint = service.endpoint;
    assert_refused(&result(&config, &|| true), Failure::Cancelled);
    config.enabled = false;
    let disabled = result(&config, &|| false);
    assert_eq!(disabled.diagnostics[0].code, "ai_disabled");
    assert!(availability::Failure::from_result(&disabled).is_none());
    assert!(service.paths().is_empty());
}
#[test]
fn expired_deadline_is_typed_and_never_connects() {
    let service = Service::new("{}".into(), "{}".into(), "{}".into());
    let error = http::request(service.endpoint, "GET", "/api/version", b"", 4096,
        Instant::now() - Duration::from_secs(1), &|| false).unwrap_err();
    assert_eq!(error.downcast_ref::<Failure>(), Some(&Failure::DeadlineExceeded));
    assert!(service.paths().is_empty());
}
#[test]
fn unknown_changed_and_effect_bearing_statuses_are_not_trusted() {
    let inv = invocation(&super::tests::configuration());
    let mut value = failure_result(&inv, Failure::ModelMissing).unwrap();
    value.diagnostics[0].message.push_str(" PRIVATE-SERVICE-BODY");
    assert!(availability::Failure::from_result(&value).is_none());
    value = failure_result(&inv, Failure::ModelMissing).unwrap();
    value.outcome = ExtensionOutcome::Failed;
    assert!(availability::Failure::from_result(&value).is_none());
    value = failure_result(&inv, Failure::ModelMissing).unwrap();
    value.diagnostics[0].code = "unknown_local_status".into();
    assert!(availability::Failure::from_result(&value).is_none());
    value = failure_result(&inv, Failure::ModelMissing).unwrap();
    value.observed_effects.insert(ExtensionEffect::Network);
    assert!(availability::Failure::from_result(&value).is_none());
}
