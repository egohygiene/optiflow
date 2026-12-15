//! Public SDK/CLI geometry checks. They do not execute a native media provider.
use optiflow::media_geometry::{self, Operation, Rectangle, Request};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn execute(directory: &Path, request: &Path) -> Output {
    let providers = directory.join("empty-provider-path");
    fs::create_dir_all(&providers).expect("empty provider directory");
    Command::new(env!("CARGO_BIN_EXE_optiflow"))
        .current_dir(directory)
        .env("PATH", &providers)
        .arg("--state-directory")
        .arg(directory.join("unused-state"))
        .args(["--json", "media", "geometry-plan", "--request"])
        .arg(request)
        .output()
        .expect("run compiled public CLI")
}

fn envelope(output: &Output) -> Value {
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    let value: Value = serde_json::from_slice(&output.stdout).expect("one JSON envelope");
    assert_eq!(
        output.status.code().map(i64::from),
        value["outcome"]["exit_code"].as_i64()
    );
    value
}

#[test]
fn public_cli_matches_sdk_and_preserves_the_frozen_request_without_provider_or_state() {
    let root = tempfile::tempdir().expect("workspace");
    let raw = include_bytes!("../examples/media/geometry-request.json");
    let mut request = Request::from_json_slice(raw).expect("public typed request");
    request.operation = Operation::Crop {
        rectangle: Rectangle { x: 438, y: 0, width: 404, height: 720 },
        output: None,
    };
    request.alignment.width = 2;
    request.alignment.height = 2;
    request.allow_upscale = false;
    request.allow_aspect_distortion = false;
    let bytes = serde_json::to_vec(&request).expect("frozen geometry document");
    let path = root.path().join("native crop request.json");
    fs::write(&path, &bytes).expect("selected request");
    let expected = media_geometry::resolve(&request).expect("public library resolution");
    expected.validate().expect("public plan validation");

    let output = execute(root.path(), &path);
    let value = envelope(&output);
    assert!(output.status.success(), "{value}");
    assert_eq!(value["result"], serde_json::to_value(expected).unwrap());
    assert_eq!(value["result"]["payload"]["canvas"]["width"], 404);
    assert_eq!(value["result"]["payload"]["canvas"]["height"], 720);
    assert_eq!(value["result"]["payload"]["provider_invoked"], false);
    assert_eq!(value["result"]["payload"]["source_mutation"], false);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert!(!root.path().join("unused-state").exists());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
}

#[test]
fn public_cli_refuses_out_of_bounds_geometry_and_unknown_filters_without_artifacts() {
    let root = tempfile::tempdir().expect("workspace");
    let original: Value =
        serde_json::from_slice(include_bytes!("../examples/media/geometry-request.json")).unwrap();
    let mut outside = original.clone();
    outside["operation"] = serde_json::json!({
        "kind": "crop",
        "rectangle": {"x": 1000, "y": 0, "width": 404, "height": 720},
        "output": null
    });
    outside["alignment"] = serde_json::json!({"width": 2, "height": 2});
    let mut injected = original;
    injected["operation"]["filter"] = Value::String("movie=/unselected/input".into());

    for (name, document) in [("outside.json", outside), ("unknown-filter.json", injected)] {
        let selected = root.path().join(name);
        let bytes = serde_json::to_vec(&document).unwrap();
        fs::write(&selected, &bytes).unwrap();
        assert!(Request::from_json_slice(&bytes).is_err());
        let output = execute(root.path(), &selected);
        let value = envelope(&output);
        assert!(!output.status.success());
        assert!(value["result"].is_null());
        assert_eq!(fs::read(&selected).unwrap(), bytes);
    }
    assert!(!root.path().join("unused-state").exists());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 3);
}
