//! Pure setup-selection controls, authored but NOT RUN. No executable, model,
//! service, output directory or SDK provider is observed by these cases.
use super::*;
use serde_json::{Value, json};

fn example() -> Value {
    serde_json::from_slice(include_bytes!(
        "../../../../examples/local-explanation-setup-request-v1.json"
    ))
    .expect("public inert complete setup example")
}

fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).expect("synthetic JSON")
}

fn selection() -> Value {
    let mut value = example();
    value["schema"] = json!(SELECTION_SCHEMA);
    let deployment = value["deployment"].as_object_mut().expect("deployment");
    deployment.remove("context_tokens");
    deployment.remove("output_tokens");
    value
}

fn configured(context_tokens: Option<u64>, output_tokens: Option<u64>) -> State {
    let mut state = State::default();
    state
        .setup_limits
        .apply(
            &GenerationLimits {
                context_tokens,
                output_tokens,
            },
            PolicySourceKind::ProjectConfiguration,
            "/private-canary/configuration",
        )
        .expect("bounded synthetic configured limits");
    state
}

fn assert_path_free(explanation: &SettingExplanation) {
    assert!(explanation.provenance.path.is_none());
    assert!(
        explanation
            .shadowed_values
            .iter()
            .all(|shadowed| shadowed.provenance.path.is_none())
    );
    assert!(!explanation.affects_evidence);
    assert!(!explanation.locked);
    let public = serde_json::to_string(explanation).expect("redacted explanation");
    assert!(!public.contains("private-canary"));
}

#[test]
fn complete_v1_request_retains_exact_typed_bytes_over_conflicting_configuration() {
    let raw = bytes(&example());
    let original = Request::from_json_slice(&raw).expect("existing complete v1 request");
    let state = configured(Some(512), Some(511));
    let before = serde_json::to_value(&state).unwrap();
    let resolved = resolve_setup(&raw, &state, &GenerationLimits::default()).unwrap();

    assert_eq!(
        serde_json::to_vec(&resolved.request).unwrap(),
        serde_json::to_vec(&original).unwrap()
    );
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
    assert_eq!(resolved.context_tokens.value, json!(8192));
    assert_eq!(resolved.output_tokens.value, json!(512));
    assert!(matches!(
        &resolved.context_tokens.provenance.source,
        PolicySourceKind::CommandLine
    ));
    assert!(
        resolved
            .context_tokens
            .shadowed_values
            .iter()
            .any(|old| old.value == json!(512))
    );
    assert_path_free(&resolved.context_tokens);
    assert_path_free(&resolved.output_tokens);
}

#[test]
fn selection_fills_only_omitted_leaves_and_explicit_document_values_win() {
    let state = configured(Some(4096), Some(128));
    let mut selected = selection();
    let resolved = resolve_setup(&bytes(&selected), &state, &GenerationLimits::default())
        .expect("both omitted leaves use configured values");
    assert_eq!(resolved.request.deployment.context_tokens, 4096);
    assert_eq!(resolved.request.deployment.output_tokens, 128);
    assert_eq!(
        resolved.request.schema,
        "optiflow.local-explanation-setup-request.v1"
    );

    selected["deployment"]["context_tokens"] = json!(2048);
    let resolved = resolve_setup(&bytes(&selected), &state, &GenerationLimits::default()).unwrap();
    assert_eq!(resolved.request.deployment.context_tokens, 2048);
    assert_eq!(resolved.request.deployment.output_tokens, 128);
    assert!(matches!(
        &resolved.context_tokens.provenance.source,
        PolicySourceKind::CommandLine
    ));
    assert!(matches!(
        &resolved.output_tokens.provenance.source,
        PolicySourceKind::ProjectConfiguration
    ));
}

#[test]
fn explicit_cli_overrides_are_independent_per_leaf_and_have_highest_precedence() {
    let state = configured(Some(4096), Some(128));
    let raw = bytes(&example());
    for (overrides, expected_context, expected_output) in [
        (
            GenerationLimits {
                context_tokens: Some(16_384),
                output_tokens: None,
            },
            16_384,
            512,
        ),
        (
            GenerationLimits {
                context_tokens: None,
                output_tokens: Some(64),
            },
            8192,
            64,
        ),
        (
            GenerationLimits {
                context_tokens: Some(16_384),
                output_tokens: Some(64),
            },
            16_384,
            64,
        ),
    ] {
        let resolved = resolve_setup(&raw, &state, &overrides).unwrap();
        assert_eq!(resolved.request.deployment.context_tokens, expected_context);
        assert_eq!(resolved.request.deployment.output_tokens, expected_output);
        if overrides.context_tokens.is_some() {
            assert_eq!(
                resolved.context_tokens.provenance.detail,
                "explain setup-local --context-tokens"
            );
        }
        if overrides.output_tokens.is_some() {
            assert_eq!(
                resolved.output_tokens.provenance.detail,
                "explain setup-local --output-tokens"
            );
        }
    }
}

#[test]
fn absent_generation_values_have_no_invented_default_and_leave_legacy_state_omitted() {
    let state = State::default();
    assert!(state.setup_limits.is_empty());
    assert!(
        serde_json::to_value(&state)
            .unwrap()
            .get("setup_limits")
            .is_none()
    );
    let selected = selection();
    assert!(resolve_setup(&bytes(&selected), &state, &GenerationLimits::default()).is_err());
    for partial in [configured(Some(4096), None), configured(None, Some(128))] {
        assert!(
            resolve_setup(&bytes(&selected), &partial, &GenerationLimits::default()).is_err()
        );
    }
    let mut missing_context = selected.clone();
    missing_context["deployment"]["output_tokens"] = json!(128);
    assert!(
        resolve_setup(&bytes(&missing_context), &state, &GenerationLimits::default()).is_err()
    );
    let mut missing_output = selected;
    missing_output["deployment"]["context_tokens"] = json!(4096);
    assert!(
        resolve_setup(&bytes(&missing_output), &state, &GenerationLimits::default()).is_err()
    );
}

#[test]
fn individual_limits_and_final_resolved_pair_are_checked_without_wrapping() {
    let raw = bytes(&example());
    for limits in [
        GenerationLimits {
            context_tokens: Some(511),
            output_tokens: None,
        },
        GenerationLimits {
            context_tokens: Some(32_769),
            output_tokens: None,
        },
        GenerationLimits {
            context_tokens: Some(u64::MAX),
            output_tokens: None,
        },
        GenerationLimits {
            context_tokens: None,
            output_tokens: Some(0),
        },
        GenerationLimits {
            context_tokens: None,
            output_tokens: Some(2049),
        },
        GenerationLimits {
            context_tokens: None,
            output_tokens: Some(u64::MAX),
        },
    ] {
        assert!(resolve_setup(&raw, &State::default(), &limits).is_err());
    }

    for (context, output) in [(512, 1), (32_768, 2048)] {
        let resolved = resolve_setup(
            &bytes(&selection()),
            &configured(Some(context), Some(output)),
            &GenerationLimits::default(),
        )
        .expect("valid inclusive per-leaf boundaries and strict final pair");
        assert_eq!(resolved.request.deployment.context_tokens, context);
        assert_eq!(resolved.request.deployment.output_tokens, output);
    }
    for output in [512, 513] {
        assert!(
            resolve_setup(
                &bytes(&selection()),
                &configured(Some(512), Some(output)),
                &GenerationLimits::default(),
            )
            .is_err()
        );
    }

    // A configured pair is not the final selected pair: an explicit document
    // value can make the individually valid leaves jointly compatible.
    let mut selected = selection();
    selected["deployment"]["context_tokens"] = json!(1024);
    let resolved = resolve_setup(
        &bytes(&selected),
        &configured(Some(512), Some(513)),
        &GenerationLimits::default(),
    )
    .expect("cross-field relation is evaluated after layer resolution");
    assert_eq!(resolved.request.deployment.context_tokens, 1024);
    assert_eq!(resolved.request.deployment.output_tokens, 513);
}

#[test]
fn request_and_selection_are_closed_and_null_does_not_mean_omitted() {
    let state = configured(Some(4096), Some(128));
    for mut raw in [example(), selection()] {
        raw["unexpected"] = json!("private-canary");
        assert!(resolve_setup(&bytes(&raw), &state, &GenerationLimits::default()).is_err());
    }
    for mutation in 0..10 {
        let mut raw = selection();
        match mutation {
            0 => raw["deployment"]["context_tokens"] = Value::Null,
            1 => raw["deployment"]["output_tokens"] = Value::Null,
            2 => raw["deployment"]["context_tokens"] = json!("4096"),
            3 => raw["deployment"]["context_tokens"] = json!(-1),
            4 => raw["deployment"]["output_tokens"] = json!(1.5),
            5 => raw["deployment"]["extra"] = json!(true),
            6 => raw["deployment"] = json!([]),
            7 => raw["schema"] = json!("optiflow.local-explanation-setup-selection.v999"),
            8 => raw["template"] = Value::Null,
            _ => {
                raw.as_object_mut().unwrap().remove("executable");
            }
        }
        assert!(resolve_setup(&bytes(&raw), &state, &GenerationLimits::default()).is_err());
    }
    for raw in [Value::Null, json!([]), json!("private-canary")] {
        assert!(resolve_setup(&bytes(&raw), &state, &GenerationLimits::default()).is_err());
    }
}

#[test]
fn numeric_resolution_preserves_every_other_selection_field_and_the_enabled_veto_is_separate() {
    let mut selected = selection();
    selected["enabled"] = json!(true);
    selected["executable"] = json!("/private-canary/exact-optiflow");
    selected["working_directory"] = json!("/private-canary/exact-work");
    selected["template"] = json!("Keep private-canary template bytes unchanged.");
    selected["deployment"]["endpoint"] = json!("127.0.0.2:12345");
    selected["deployment"]["runtime_version"] = json!("fixture-release");
    selected["deployment"]["model_name"] = json!("fixture:exact");
    selected["deployment"]["model_sha256"] = json!("b".repeat(64));
    let mut state = configured(Some(4096), Some(128));
    state.apply(false, PolicySourceKind::Environment);
    let resolved = resolve_setup(
        &bytes(&selected),
        &state,
        &GenerationLimits {
            context_tokens: None,
            output_tokens: Some(64),
        },
    )
    .unwrap();

    let mut expected = selected;
    expected["schema"] = json!("optiflow.local-explanation-setup-request.v1");
    expected["deployment"]["context_tokens"] = json!(4096);
    expected["deployment"]["output_tokens"] = json!(64);
    assert_eq!(serde_json::to_value(&resolved.request).unwrap(), expected);
    assert!(!state.enabled);
    assert!(resolved.request.enabled);
    assert_path_free(&resolved.context_tokens);
    assert_path_free(&resolved.output_tokens);
    for explanation in [&resolved.context_tokens, &resolved.output_tokens] {
        let redacted = serde_json::to_string(explanation).unwrap();
        assert!(!redacted.contains("fixture:exact"));
        assert!(!redacted.contains("127.0.0.2"));
        assert!(!redacted.contains("fixture-release"));
    }
}

#[test]
fn provenance_retains_numeric_shadowing_without_request_or_configuration_paths() {
    let mut state = configured(Some(4096), Some(128));
    state
        .setup_limits
        .apply(
            &GenerationLimits {
                context_tokens: Some(8192),
                output_tokens: None,
            },
            PolicySourceKind::Environment,
            "/private-canary/environment",
        )
        .unwrap();
    let mut selected = selection();
    selected["deployment"]["context_tokens"] = json!(2048);
    let resolved = resolve_setup(
        &bytes(&selected),
        &state,
        &GenerationLimits {
            context_tokens: None,
            output_tokens: Some(64),
        },
    )
    .unwrap();
    assert_eq!(resolved.context_tokens.value, json!(2048));
    assert_eq!(resolved.output_tokens.value, json!(64));
    for value in [json!(4096), json!(8192)] {
        assert!(
            resolved
                .context_tokens
                .shadowed_values
                .iter()
                .any(|old| old.value == value)
        );
    }
    assert_path_free(&resolved.context_tokens);
    assert_path_free(&resolved.output_tokens);
    for setting in [CONTEXT_SETTING, OUTPUT_SETTING] {
        assert_path_free(&state.setup_limits.explain(setting).unwrap());
    }
    assert!(state.setup_limits.explain("explanation.unregistered").is_none());
}
