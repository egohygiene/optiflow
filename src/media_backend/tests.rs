use super::*;
fn pin(byte: &str) -> EvidenceDigest {
    EvidenceDigest { algorithm:"blake3-256".into(), value:byte.repeat(64) }
}
pub(super) fn request() -> Request {
    Request {
        schema:REQUEST_SCHEMA.into(),
        provider:Provider {content_digest:pin("a"),build_digest:pin("b"),version:"8.0.1".into(),
            host_os:"linux".into(),host_architecture:"x86_64".into()},
        requested:Profile {backend:Backend::Software,container:ContainerPath::DirectMp4,
            pixel_format:PixelFormat::Yuv420p,width:576,height:1024,width_alignment:2,height_alignment:2},
        software_fallback:None,evidence:vec![],
    }
}
#[test]
fn software_preparation_is_explicit_and_not_invocation_or_qualification() {
    let plan=resolve(&request()).unwrap();
    assert_eq!(plan.payload.effective_encoder.as_deref(),Some("libx264"));
    assert_eq!(plan.payload.selection,"prepared");
    assert!(!plan.payload.provider_invoked && !plan.payload.native_qualified && !plan.payload.execution_authority);
    plan.validate().unwrap();
}
#[test]
fn listed_or_reviewed_hardware_references_cannot_enable_a_runner() {
    let mut r=request();r.requested.backend=Backend::MediaCodec;r.requested.pixel_format=PixelFormat::Nv12;
    for stage in [EvidenceStage::CompiledListed,EvidenceStage::Initialized,EvidenceStage::SampleOperational,
        EvidenceStage::IndependentlyDecoded,EvidenceStage::PerceptuallyReviewed,EvidenceStage::ContainerCompatible] {
        r.evidence.push(EvidenceReference{stage,subject_digest:r.subject_digest().unwrap(),record_digest:pin("c")});
    }
    let p=resolve(&r).unwrap();
    assert_eq!(p.payload.selection,"unavailable");
    assert!(p.payload.effective_profile.is_none());
    assert_eq!(p.payload.request.evidence.len(),6);
}
#[test]
fn explicit_prelaunch_fallback_records_changed_container_and_pixel_policy() {
    let mut r=request();let software=r.requested.clone();
    r.requested.backend=Backend::MediaCodec;r.requested.pixel_format=PixelFormat::Nv12;
    r.requested.container=ContainerPath::StagedMpegTsToMp4;
    r.software_fallback=Some(software.clone());
    let p=resolve(&r).unwrap();
    assert_eq!(p.payload.effective_profile,Some(software));
    assert_eq!(p.payload.selection,"prepared_with_explicit_fallback");
    assert!(!p.payload.post_invocation_fallback && !p.payload.automatic_retry);
}
#[test]
fn fallback_cannot_resize_or_change_unselected_geometry() {
    let mut r=request();r.requested.backend=Backend::Nvenc;
    let mut fallback=r.requested.clone();fallback.backend=Backend::Software;fallback.width=720;
    r.software_fallback=Some(fallback);assert!(resolve(&r).is_err());
    r.software_fallback=None;r.requested.width=575;assert!(resolve(&r).is_err());
}
#[test]
fn evidence_is_scoped_to_exact_build_host_geometry_and_stage() {
    let mut r=request();
    r.evidence.push(EvidenceReference{stage:EvidenceStage::CompiledListed,subject_digest:r.subject_digest().unwrap(),record_digest:pin("c")});
    let original=resolve(&r).unwrap().plan_digest;
    r.provider.build_digest=pin("d");assert!(resolve(&r).is_err());
    r.evidence.clear();assert_ne!(resolve(&r).unwrap().plan_digest,original);
    let reference=EvidenceReference{stage:EvidenceStage::CompiledListed,subject_digest:r.subject_digest().unwrap(),record_digest:pin("c")};
    r.evidence=vec![reference.clone(),reference];assert!(resolve(&r).is_err());
}
#[test]
fn json_refuses_unknown_duplicate_positional_and_oversize_fields() {
    let raw=serde_json::to_vec(&request()).unwrap();
    assert!(Request::from_json_slice(&raw).is_ok());
    let mut value=serde_json::to_value(request()).unwrap();value["shell"]=serde_json::json!("false");
    assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    assert!(Request::from_json_slice(br#"[]"#).is_err());
    let duplicate=String::from_utf8(raw).unwrap().replacen("\"evidence\":[]","\"evidence\":[],\"evidence\":[]",1);
    assert!(Request::from_json_slice(duplicate.as_bytes()).is_err());
    assert!(Request::from_json_slice(&vec![b' ';32_769]).is_err());
}
