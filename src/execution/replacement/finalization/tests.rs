//! Authored refusal controls; NOT RUN. All filesystem bindings are synthetic.
use super::*;
fn fixture()->(ReplacementPlan,Approval,Preview){
    let directory=|path:&str,id:&str|DirectoryBinding{path:NativePath::from_path(std::path::Path::new(path)),
        identity:crate::filesystem::identity::FilesystemIdentity{platform:"linux".into(),filesystem_id:"1".into(),
            file_id:id.into(),link_count:Some(1)},mode:448,uid:1000,gid:1000};
    let source=FileBinding{directory:directory("/synthetic/source","dir"),
        path:NativePath::from_path(std::path::Path::new("/synthetic/source/input.png")),
        identity:crate::filesystem::identity::FilesystemIdentity{platform:"linux".into(),filesystem_id:"1".into(),
            file_id:"source".into(),link_count:Some(1)},size_bytes:100,modified_unix_ns:1,changed_unix_ns:1,
        mode:384,uid:1000,gid:1000,blake3:"a".repeat(64)};
    let mut candidate=source.clone();candidate.size_bytes=80;candidate.blake3="b".repeat(64);
    candidate.path=NativePath::from_path(std::path::Path::new("/synthetic/candidate/candidate.png"));
    let body=PlanBody{operation:"replace_validated_png.v1".into(),source:source.clone(),candidate:candidate.clone(),
        candidate_set:NativePath::from_path(std::path::Path::new("/synthetic/candidate")),marker_blake3:"c".repeat(64),
        evidence_blake3:"d".repeat(64),state:directory("/synthetic/state","state"),retention:directory("/synthetic/retention","retention"),
        limits:Limits{maximum_file_bytes:1024,free_space_reserve_bytes:1024,journal_budget_bytes:65536},
        evidence_policy_fingerprint:"e".repeat(64),encoded_logical_reduction_bytes:20,
        original_disposition:"retain_for_restore".into(),qualification:"unqualified_source_checkpoint".into()};
    let plan=ReplacementPlan{schema:PLAN_SCHEMA.into(),fingerprint:hash(&body).unwrap(),body};
    let approval=super::super::approve(&plan,"synthetic-only".into()).unwrap();
    let body=PreviewBody{plan_fingerprint:plan.fingerprint.clone(),replacement_authorization_id:approval.authorization_id.clone(),
        committed_event_blake3:"f".repeat(64),retained_original:source,published:candidate,
        producer_version:env!("CARGO_PKG_VERSION").into(),irreversible_notice:NOTICE.into()};
    let preview=Preview{schema:PREVIEW_SCHEMA.into(),fingerprint:hash(&body).unwrap(),body};
    (plan,approval,preview)
}
#[test]fn restorable_authority_is_not_the_separate_irreversible_document(){
    let (_plan,approval,preview)=fixture();
    assert!(Authorization::from_json_slice(&serde_json::to_vec(&approval).unwrap()).is_err());
    assert!(authorize(&preview,"wrong-reviewed-fingerprint","operator".into()).is_err());
    let a=authorize(&preview,&preview.fingerprint,"operator".into()).unwrap();
    assert_eq!(a.body.authority,"irreversible_retained_png_original_disposal");
}
#[test]fn qualification_still_refuses_before_any_synthetic_state_is_opened(){
    let (plan,approval,preview)=fixture();
    let a=authorize(&preview,&preview.fingerprint,"operator".into()).unwrap();
    let error=commit(&plan,&approval,&preview,&a,&plan.body.evidence_policy_fingerprint,&SignalState::default()).unwrap_err();
    assert!(error.to_string().contains("qualification"));
}
#[test]fn changing_the_irreversible_notice_cannot_be_hidden_by_rehashing(){
    let (_plan,_approval,mut preview)=fixture();
    preview.body.irreversible_notice="delete_current_source".into();preview.fingerprint=hash(&preview.body).unwrap();
    assert!(preview.validate().is_err());
}
