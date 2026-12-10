//! Synthetic controls only: fake providers do not qualify actual SVGO/resvg.
use super::*;
const SOURCE: &str = include_str!("../../tests/fixtures/svg/source.svg");
const CANDIDATE: &str = include_str!("../../tests/fixtures/svg/candidate.svg");
fn svg(body: &str) -> String {
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='32' height='32' viewBox='0 0 32 32'>{body}</svg>")
}
#[test]
fn strict_structure_preserves_geometry_ids_metadata_and_license_content() {
    let a = validation::inspect(SOURCE.as_bytes()).unwrap();
    let b = validation::inspect(CANDIDATE.as_bytes()).unwrap();
    validation::compare(&a, &b).unwrap();
    for altered in [
        CANDIDATE.replace("H32", "H31"),
        CANDIDATE.replace("Example Vector", "Different title"),
        CANDIDATE.replace("<license>MIT", "<license>Other"),
        CANDIDATE.replace("Copyright 2026", "Copyright 2027"),
        CANDIDATE.replace("id=\"mark\"", "id=\"other\""),
        CANDIDATE.replace("viewBox=\"0 0 32 32\"", "viewBox=\"0 0 31 32\""),
    ] {
        assert!(validation::compare(&a, &validation::inspect(altered.as_bytes()).unwrap()).is_err());
    }
}
#[test]
fn meaningful_comment_metadata_whitespace_and_child_namespaces_are_preserved() {
    for original in [
        svg("<!-- Important license --><path d='M0 0H2V2Z'/>"),
        svg("<metadata><license> MIT </license></metadata><path d='M0 0H2V2Z'/>"),
        svg("<g xmlns:lic='urn:rights' data-kind='lic:Restricted'><path d='M0 0H2V2Z'/></g>"),
    ] {
        let altered = original.replace(" Important license ", "Important license")
            .replace(" MIT ", "MIT").replace(" xmlns:lic='urn:rights'", "");
        let a = validation::inspect(original.as_bytes()).unwrap();
        let b = validation::inspect(altered.as_bytes()).unwrap();
        assert!(validation::compare(&a, &b).is_err(), "normalization is not preservation");
    }
}
#[test]
fn resources_active_content_unknown_namespaces_and_invalid_geometry_are_refused() {
    for body in [
        "<script>alert(1)</script>", "<foreignObject/>", "<text>font-dependent</text>",
        "<style>path{fill:red}</style>", "<image href='/controlled/no-read.svg'/>",
        "<image href='data:image/svg+xml,x'/>", "<use href='https://example.invalid/x.svg'/>",
        "<use href='file:///controlled/no-read.svg'/>", "<path onload='x' d='M0 0Z'/>",
        "<path style='fill:red' d='M0 0Z'/>", "<animate attributeName='x'/>",
        "<q:path xmlns:q='urn:unsupported' d='M0 0Z'/>",
        "<path d='MNaN 0Z'/>", "<path d='M1e9999 0Z'/>", "<path d='M1e-200 0Z'/>", "<path d='M0 0L'/>",
        "<path transform='scale(1e9999)' d='M0 0Z'/>",
        "<path points='0 0 1x'/>", "<path id='duplicate' d='M0 0Z'/><g id='duplicate'/>",
        "<use href='#missing'/>", "<g id='a'><use href='#a'/></g>",
        "<title><path d='M0 0Z'/></title>",
        "<path d='M0 0Z' pathLength='-1'/>", "<path d='M0 0Z' stroke-miterlimit='0.5'/>",
        "<metadata><style>@import url(https://example.invalid/x)</style></metadata>",
        "<metadata><iframe xmlns='http://www.w3.org/1999/xhtml' src='https://example.invalid/'/></metadata>",
        "<metadata><image href='/controlled/no-read.svg'/></metadata>",
        "<metadata><x:record xmlns:x='urn:unknown'>not admitted</x:record></metadata>",
    ] {
        assert!(validation::inspect(svg(body).as_bytes()).is_err(), "{body}");
    }
    for raw in [
        "<!DOCTYPE svg><svg xmlns='http://www.w3.org/2000/svg'/>".to_owned(),
        SOURCE.replace("viewBox=\"0 0 32 32\"", "viewBox=\"0 0 32 32 9\""),
        SOURCE.replace("width=\"32\"", "width=\"32.5\""),
        SOURCE.replace("viewBox=\"0 0 32 32\"", "viewBox=\"10000000 0 0.000001 32\""),
        SOURCE.replace("</svg>", "</g>"),
    ] {
        assert!(validation::inspect(raw.as_bytes()).is_err());
    }
}
#[test]
fn namespace_bound_local_references_aria_and_inert_license_records_are_supported() {
    let raw = svg("<defs><path id='shape' d='M0 0H4V4Z'/></defs><title id='label'>Label</title><use xmlns:xlink='http://www.w3.org/1999/xlink' xlink:href='#shape' aria-labelledby='label'/><metadata><rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'><rdf:Description rdf:about='https://example.invalid/license'/></rdf:RDF></metadata>");
    let facts = validation::inspect(raw.as_bytes()).unwrap();
    assert_eq!(facts.references, vec!["label", "shape"]);
}
fn png(width: u32, color: [u8; 4]) -> Vec<u8> {
    png_size(width, width, color)
}
fn png_size(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let pixels: Vec<_> = (0..width * height).flat_map(|_| color).collect();
        writer.write_image_data(&pixels).unwrap();
    }
    bytes
}
#[test]
fn independent_decoded_pixels_must_match_not_just_svg_byte_savings() {
    let a = png(64, [255, 0, 0, 255]);
    let b = png(64, [0, 0, 255, 255]);
    assert!(compare_render(&a, &a, 64, 64, Limits::default()).is_ok());
    assert!(compare_render(&a, &b, 64, 64, Limits::default()).is_err());
    assert!(compare_render(&a, &a, 256, 256, Limits::default()).is_err());
    assert!(compare_render(b"not PNG", &a, 64, 64, Limits::default()).is_err());
}
#[test]
fn non_square_comparison_uses_pinned_resvg_ceil_geometry() {
    let facts = validation::inspect(include_bytes!("../../tests/fixtures/svg/aspect-3x1.svg")).unwrap();
    assert_eq!(expected_height(&facts, 64), 22);
    let correct = png_size(64, 22, [255, 0, 0, 255]);
    assert!(compare_render(&correct, &correct, 64, expected_height(&facts, 64), Limits::default()).is_ok());
    let rounded = png_size(64, 21, [255, 0, 0, 255]);
    assert!(compare_render(&rounded, &rounded, 64, expected_height(&facts, 64), Limits::default()).is_err());
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod native {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use model::{ExecutablePin, FilePin, Tools};
    use crate::domain::NativePath;
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt, symlink};
    use std::time::Duration;
    use tempfile::{TempDir, tempdir};
    fn quote(path: &Path) -> String {
        format!("'{}'", path.to_str().unwrap().replace('\'', "'\\''"))
    }
    fn executable(path: &Path, body: &str) {
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fn file_pin(path: &Path) -> FilePin {
        FilePin { path: NativePath::from_path(path), blake3: digest(&fs::read(path).unwrap()) }
    }
    struct Fixture {
        _temporary: TempDir,
        root: PathBuf,
        source: PathBuf,
        candidate: PathBuf,
        request: Request,
    }
    impl Fixture {
        fn new(body: Option<&str>) -> Self {
            let temporary = tempdir().unwrap();
            let directory = temporary.path().canonicalize().unwrap().join("spaces \" quotes ' Unicode-é-雪");
            fs::DirBuilder::new().mode(0o700).create(&directory).unwrap();
            let root = directory.join("store");
            fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
            let source = directory.join("original é.svg");
            let candidate = directory.join("provider-candidate.svg");
            fs::write(&source, SOURCE).unwrap();
            fs::write(&candidate, CANDIDATE).unwrap();
            let bundle = directory.join("svgo-browser.mjs");
            fs::write(&bundle, b"synthetic bundle; not actual SVGO qualification").unwrap();
            let node = directory.join("node-fixture");
            let default_body = format!("/bin/cat >/dev/null\n/bin/cat {}", quote(&candidate));
            let script = format!(
                "if [ \"$1\" = --version ]; then printf 'v22.16.0\\n'; exit 0; fi\nif [ \"$4\" = --identity ]; then printf '4.0.0\\n'; exit 0; fi\n{}",
                body.unwrap_or(&default_body),
            );
            executable(&node, &script);
            let resvg = directory.join("resvg-fixture");
            let mut renderer = "if [ \"$1\" = --version ]; then printf '0.45.1\\n'; exit 0; fi\nif [ \"${10}\" != --resources-dir ] || [ \"${11}\" != . ]; then printf \"Warning: Make sure to set --resources-dir when reading SVG from stdin.\\n\" >&2; exit 18; fi\n/bin/cat >/dev/null\ncase \"$9\" in\n".to_owned();
            for width in WIDTHS {
                let output = directory.join(format!("render-{width}.png"));
                fs::write(&output, png(width, [255,0,0,255])).unwrap();
                renderer.push_str(&format!("{width}) /bin/cat {} ;;\n", quote(&output)));
            }
            renderer.push_str("*) exit 17 ;;\nesac");
            executable(&resvg, &renderer);
            let request = Request {
                schema: model::REQUEST_SCHEMA.to_owned(), profile: PROFILE.to_owned(),
                source: NativePath::from_path(&source),
                tools: Tools {
                    node: ExecutablePin { file: file_pin(&node), version_output: "v22.16.0".to_owned() },
                    svgo_bundle: file_pin(&bundle),
                    resvg: ExecutablePin { file: file_pin(&resvg), version_output: "0.45.1".to_owned() },
                },
                limits: Limits::default(),
            };
            Self { _temporary: temporary, root, source, candidate, request }
        }
        fn plan(&self) -> Plan {
            plan(&self.request, &EvidenceDigest { algorithm: "blake3-256".to_owned(), value: "1".repeat(64) }).unwrap()
        }
        fn source_snapshot(&self) -> (Vec<u8>, crate::png_production::SourceSnapshot) {
            read_source(&self.source, self.request.limits.source_bytes).unwrap()
        }
        fn assert_no_committed_set(&self) {
            for entry in fs::read_dir(&self.root).unwrap() {
                let name = entry.unwrap().file_name().to_string_lossy().into_owned();
                assert!(Uuid::parse_str(&name).is_err(), "unexpected published set");
            }
        }
    }
    #[test]
    fn planning_is_deterministic_and_does_not_execute_tools_or_touch_source() {
        let fixture = Fixture::new(Some("exit 19"));
        let before = fixture.source_snapshot();
        let first = fixture.plan();
        let second = fixture.plan();
        assert_eq!(first.fingerprint, second.fingerprint);
        assert_eq!(before, fixture.source_snapshot());
        assert!(fs::read_dir(&fixture.root).unwrap().next().is_none());
        assert_eq!(serde_json::to_value(&first).unwrap(), serde_json::to_value(&second).unwrap());
    }
    #[test]
    fn unexpected_renderer_diagnostics_still_refuse_and_preserve_source() {
        let mut fixture=Fixture::new(None);
        let renderer=fixture.request.tools.resvg.file.path.to_path_buf();
        executable(&renderer,"if [ \"$1\" = --version ]; then printf '0.45.1\\n'; exit 0; fi\nprintf 'unexpected renderer warning\\n' >&2\n/bin/cat >/dev/null\nexit 0");
        fixture.request.tools.resvg.file=file_pin(&renderer);
        let before=fixture.source_snapshot();
        assert!(produce(&fixture.plan(),&fixture.root,||false).is_err());
        fixture.assert_no_committed_set();
        assert_eq!(before,fixture.source_snapshot());
    }
    #[test]
    fn candidate_publication_preserves_source_and_reader_refuses_tampering() {
        let fixture = Fixture::new(None);
        let before = fixture.source_snapshot();
        let receipt = produce(&fixture.plan(), &fixture.root, || false).unwrap();
        assert_eq!(before, fixture.source_snapshot());
        assert_eq!(receipt.encoded_logical_reduction_bytes, (SOURCE.len()-CANDIDATE.len()) as u64);
        let id = Uuid::parse_str(&receipt.set_id).unwrap();
        let directory = receipt.directory.to_path_buf();
        assert_eq!(inspect(&fixture.root, id).unwrap().status, "committed");
        let retained = fs::read(directory.join(artifact::EVIDENCE)).unwrap();
        assert_eq!(recover(&fixture.root, id).unwrap().status, "committed");
        assert_eq!(retained, fs::read(directory.join(artifact::EVIDENCE)).unwrap());
        fs::write(directory.join(artifact::CANDIDATE), b"tampered").unwrap();
        assert!(inspect(&fixture.root, id).is_err());
        assert_eq!(before, fixture.source_snapshot());
    }
    #[test]
    fn malformed_changed_and_nonbeneficial_candidates_never_publish() {
        for candidate in [b"not SVG".as_slice(), SOURCE.as_bytes(), b"<svg/>".as_slice()] {
            let fixture = Fixture::new(None);
            fs::write(&fixture.candidate, candidate).unwrap();
            let before = fixture.source_snapshot();
            assert!(produce(&fixture.plan(), &fixture.root, || false).is_err());
            fixture.assert_no_committed_set();
            assert_eq!(before, fixture.source_snapshot());
        }
        let fixture = Fixture::new(None);
        fs::write(&fixture.candidate, CANDIDATE.replace("fill=\"red\"", "fill=\"blue\"")).unwrap();
        let before = fixture.source_snapshot();
        assert!(produce(&fixture.plan(), &fixture.root, || false).is_err());
        assert_eq!(before, fixture.source_snapshot());
    }
    #[test]
    fn changed_source_tools_missing_renderer_and_symlinks_refuse() {
        let fixture = Fixture::new(None);
        let frozen = fixture.plan();
        fs::write(&fixture.source, SOURCE.replace("red", "blue")).unwrap();
        let changed = fixture.source_snapshot();
        assert!(produce(&frozen, &fixture.root, || false).is_err());
        assert_eq!(changed, fixture.source_snapshot());
        let fixture = Fixture::new(None);
        let frozen = fixture.plan();
        let node = fixture.request.tools.node.file.path.to_path_buf();
        executable(&node, "exit 23");
        assert!(produce(&frozen, &fixture.root, || false).is_err());
        let fixture = Fixture::new(None);
        fs::remove_file(fixture.request.tools.resvg.file.path.to_path_buf()).unwrap();
        assert!(plan(&fixture.request, &EvidenceDigest { algorithm: "blake3-256".to_owned(), value: "1".repeat(64) }).is_err());
        let fixture = Fixture::new(None);
        let linked = fixture.root.join("linked.svg");
        symlink(&fixture.source, &linked).unwrap();
        let mut request = fixture.request.clone();
        request.source = NativePath::from_path(&linked);
        assert!(plan(&request, &EvidenceDigest { algorithm: "blake3-256".to_owned(), value: "1".repeat(64) }).is_err());
    }
    #[test]
    fn cancellation_timeout_and_output_bounds_preserve_original() {
        let fixture = Fixture::new(Some("/bin/cat >/dev/null\n/bin/sleep 5"));
        let frozen = fixture.plan();
        let before = fixture.source_snapshot();
        let started = Instant::now();
        assert!(produce(&frozen, &fixture.root, || started.elapsed() > Duration::from_millis(100)).is_err());
        assert!(started.elapsed() < Duration::from_secs(3));
        assert_eq!(before, fixture.source_snapshot());
        fixture.assert_no_committed_set();
        let mut request = fixture.request.clone();
        request.limits.elapsed_ms = 100;
        let frozen = plan(&request, &EvidenceDigest { algorithm: "blake3-256".to_owned(), value: "1".repeat(64) }).unwrap();
        let started = Instant::now();
        assert!(produce(&frozen, &fixture.root, || false).is_err());
        assert!(started.elapsed() < Duration::from_secs(3));
        let fixture = Fixture::new(None);
        fs::write(&fixture.candidate, vec![b'x'; 100_000]).unwrap();
        let mut request = fixture.request.clone();
        request.limits.candidate_bytes = 1024;
        let frozen = plan(&request, &EvidenceDigest { algorithm: "blake3-256".to_owned(), value: "1".repeat(64) }).unwrap();
        let before = fixture.source_snapshot();
        assert!(produce(&frozen, &fixture.root, || false).is_err());
        fixture.assert_no_committed_set();
        assert_eq!(before, fixture.source_snapshot());
    }
    #[test]
    fn staged_markers_are_never_promoted_by_recovery() {
        let fixture = Fixture::new(None);
        let id = Uuid::now_v7();
        let staged = fixture.root.join(format!(".svg-candidate-staging-{id}"));
        fs::DirBuilder::new().mode(0o700).create(&staged).unwrap();
        fs::write(staged.join(artifact::CANDIDATE), CANDIDATE).unwrap();
        let bytes = fs::read(staged.join(artifact::CANDIDATE)).unwrap();
        assert_eq!(recover(&fixture.root, id).unwrap().status, "incomplete");
        assert_eq!(bytes, fs::read(staged.join(artifact::CANDIDATE)).unwrap());
        assert!(!fixture.root.join(id.to_string()).exists());
    }
    #[test]
    fn failed_final_parent_sync_stays_visible_but_unconfirmed() {
        let fixture = Fixture::new(None);
        let receipt = produce(&fixture.plan(), &fixture.root, || false).unwrap();
        let directory = receipt.directory.to_path_buf();
        let encoded = fs::read(directory.join(artifact::EVIDENCE)).unwrap();
        let mut evidence: Evidence = serde_json::from_slice(&encoded).unwrap();
        let id = Uuid::now_v7();
        evidence.set_id = id.to_string();
        let result = artifact::publish(&fixture.root, id, CANDIDATE.as_bytes(), &evidence, || {
            artifact::fail_publication_sync_once();
            Ok(())
        });
        assert!(result.is_err());
        assert!(fixture.root.join(id.to_string()).exists());
        assert!(!fixture.root.join(id.to_string()).join(artifact::CONFIRMATION).exists());
        assert_eq!(inspect(&fixture.root, id).unwrap().status, "incomplete");
        assert_eq!(recover(&fixture.root, id).unwrap().status, "incomplete");
    }
    #[test]
    fn closed_raw_path_contracts_and_external_plan_limits_cannot_be_bypassed() {
        let fixture = Fixture::new(None);
        let mut raw = serde_json::to_value(&fixture.request).unwrap();
        raw["source"]["unexpected"] = serde_json::json!(true);
        assert!(contracts::validate(Contract::SvgCandidateRequest, &raw).is_err());
        let mut frozen = fixture.plan();
        frozen.request.limits.decoded_render_bytes = 1;
        frozen.fingerprint = fingerprint(&frozen).unwrap();
        assert!(produce(&frozen, &fixture.root, || false).is_err());
        fixture.assert_no_committed_set();
        let mut request = fixture.request.clone();
        request.profile = "optiflow.svg-aggressive.v1".to_owned();
        assert!(plan(&request, &EvidenceDigest { algorithm: "blake3-256".to_owned(), value: "1".repeat(64) }).is_err());
    }
}
