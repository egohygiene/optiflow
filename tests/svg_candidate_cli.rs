//! Source-only SVG CLI admission, not external-tool qualification.
use std::process::Command;
#[cfg(unix)]
use std::fs;
#[test]
fn svg_candidate_help_exposes_explicit_operations() {
    let output = Command::new(env!("CARGO_BIN_EXE_optiflow"))
        .args(["candidate", "svg", "--help"]).output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    for operation in ["plan", "produce", "status", "recover"] { assert!(text.contains(operation)); }
}
#[test]
#[cfg(unix)]
fn raw_nested_path_extensions_are_rejected_before_source_or_provider_access() {
    use std::os::unix::fs::PermissionsExt;
    let temporary = tempfile::tempdir().unwrap();
    let state = temporary.path().canonicalize().unwrap();
    fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
    let mut request: serde_json::Value = serde_json::from_str(
        include_str!("../examples/svg-candidate-request-v1.json")).unwrap();
    request["source"]["unexpected"] = serde_json::json!(true);
    let input = state.join("request.json");
    let output_path = state.join("plan.json");
    fs::write(&input, serde_json::to_vec(&request).unwrap()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_optiflow"))
        .args(["--no-config", "--json", "--state-directory"]).arg(&state)
        .args(["candidate", "svg", "plan", "--request"]).arg(&input)
        .arg("--output").arg(&output_path).output().unwrap();
    assert!(!output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("contract validation failed"), "{text}");
    assert!(!output_path.exists());
}
