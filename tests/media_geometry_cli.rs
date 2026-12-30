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

#[test]
fn public_geometry_matrix_covers_portrait_edges_and_letterboxing() {
    let root = tempfile::tempdir().unwrap();
    let selected = root.path().join("portrait 夢.json");
    let mut request: Value =
        serde_json::from_slice(include_bytes!("../examples/media/geometry-request.json")).unwrap();
    let check = |request: &Value| {
        let bytes = serde_json::to_vec(request).unwrap();
        fs::write(&selected, &bytes).unwrap();
        let output = execute(root.path(), &selected);
        let response = envelope(&output);
        assert!(output.status.success(), "{response}");
        let typed = Request::from_json_slice(&bytes).unwrap();
        let expected = media_geometry::resolve(&typed).unwrap();
        expected.validate().unwrap();
        assert_eq!(response["result"], serde_json::to_value(expected).unwrap());
        assert_eq!(fs::read(&selected).unwrap(), bytes);
        let result = response["result"]["payload"].clone();
        for key in ["provider_invoked", "native_qualified", "source_mutation"] {
            assert_eq!(result[key], false);
        }
        assert_eq!(result["canvas"], serde_json::json!({"width":576,"height":1024}));
        result
    };
    for (offset, x) in [(-438, 0), (0, 438), (20, 458), (438, 876)] {
        request["operation"]["offset_x"] = serde_json::json!(offset);
        let result = check(&request);
        assert_eq!(result["crop"], serde_json::json!({"x":x,"y":0,"width":404,"height":720}));
    }
    request["operation"]["offset_x"] = serde_json::json!(0);
    request["operation"]["rounding"] = serde_json::json!("exact_aspect");
    request["allow_aspect_distortion"] = serde_json::json!(false);
    let exact = check(&request);
    assert_eq!(exact["crop"], serde_json::json!({"x":442,"y":8,"width":396,"height":704}));

    request["allow_upscale"] = serde_json::json!(false);
    request["operation"] = serde_json::json!({
        "kind":"contain","canvas":{"width":576,"height":1024},"anchor":"center",
        "offset_x":0,"offset_y":0,"background":{"red":0,"green":0,"blue":0}
    });
    let contained = check(&request);
    assert_eq!(contained["scaled"], serde_json::json!({"width":576,"height":324}));
    assert_eq!(contained["padding"], serde_json::json!([0,350,0,350]));
    assert_eq!(contained["upscaling"], false);
    assert!(!root.path().join("unused-state").exists());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
}

#[test]
fn public_geometry_matrix_refuses_unapproved_pixel_changes() {
    let root = tempfile::tempdir().unwrap();
    let selected = root.path().join("refuse.json");
    let base: Value =
        serde_json::from_slice(include_bytes!("../examples/media/geometry-request.json")).unwrap();
    for (pointer, changed) in [
        ("/source/width", serde_json::json!(1279)),
        ("/source/rotation_degrees", serde_json::json!(90)),
        ("/source/sample_aspect_ratio/numerator", serde_json::json!(2)),
        ("/operation/offset_x", serde_json::json!(1)),
        ("/operation/offset_x", serde_json::json!(440)),
        ("/operation/offset_x", serde_json::json!(-440)),
        ("/allow_upscale", serde_json::json!(false)),
        ("/allow_aspect_distortion", serde_json::json!(false)),
    ] {
        let mut request = base.clone();
        *request.pointer_mut(pointer).unwrap() = changed;
        let bytes = serde_json::to_vec(&request).unwrap();
        fs::write(&selected, &bytes).unwrap();
        assert!(Request::from_json_slice(&bytes).is_err(), "{pointer}");
        let output = execute(root.path(), &selected);
        assert!(!output.status.success(), "{pointer}");
        assert!(envelope(&output)["result"].is_null());
        assert_eq!(fs::read(&selected).unwrap(), bytes);
    }
    assert!(!root.path().join("unused-state").exists());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
}
