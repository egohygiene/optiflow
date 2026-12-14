//! Pure synthetic record projection/refusal controls, not native candidate evidence.
use super::*;
use serde_json::json;
fn records(kind:Kind)->(Vec<u8>,Vec<u8>){
    let (marker,mut evidence)=match kind {
        Kind::Png=>("optiflow.png-candidate-artifact-set.v1",json!({
            "schema":"optiflow.png-candidate-evidence.v1",
            "source":{"content":{"logical_bytes":1000}},
            "candidate":{"content":{"logical_bytes":900}},
            "encoded_logical_reduction_bytes":100,"validation":{"source_png":{"frames":1}}})),
        Kind::Svg=>("optiflow.svg-candidate-artifact-set.v1",json!({
            "schema":"optiflow.svg-candidate-evidence.v1","plan":{"source_bytes":1000},
            "candidate_bytes":900,"encoded_logical_reduction_bytes":100,"comparisons":[{},{},{}]})),
        Kind::Ffv1=>("optiflow.video-candidate-artifact-set.v2",json!({
            "schema":"optiflow.video-candidate-evidence.v2",
            "source":{"content":{"logical_bytes":1000}},
            "candidate":{"content":{"logical_bytes":900}},"encoded_bytes_saved":100,
            "validation":{"source_container":{"packets":vec![json!({});12]}}})),
    };
    evidence["private_canary"]=json!("/private/DO-NOT-FORWARD secret argv metadata");
    (serde_json::to_vec(&json!({"schema":marker})).unwrap(),serde_json::to_vec(&evidence).unwrap())
}
fn packet(kind:Kind)->Packet{
    let(m,e)=records(kind);project(kind,&m,&e).unwrap()
}
fn candidate(p:&Packet)->Candidate{
    Candidate{schema:CANDIDATE_SCHEMA.into(),packet_fingerprint:p.packet_fingerprint.clone(),
        declared_identity:DeclaredIdentity{provider_id:"fake".into(),model_id:"synthetic".into(),
            runtime_revision:"unrun".into(),profile_fingerprint:Digest::blake3(b"profile"),
            template_fingerprint:Digest::blake3(b"template"),
            output_schema_digest:Digest::blake3(include_bytes!("../../../schemas/explanation-candidate-v1.schema.json"))},
        observed_fact_ids:vec![NAMES[2].into()],suggestions:vec![],
        questions:vec![Note{text:"Review the candidate within its recorded profile.".into(),fact_ids:vec![NAMES[5].into()]}]}
}
#[test]
fn three_record_families_keep_fixed_facts_opaque_pins_and_no_private_content(){
    for kind in [Kind::Png,Kind::Svg,Kind::Ffv1] {
        let p=packet(kind);
        let encoded=serde_json::to_vec(&p).unwrap();
        let text=String::from_utf8(encoded.clone()).unwrap();
        assert!(!text.contains("DO-NOT-FORWARD") && !text.contains("/private/") && !text.contains("secret argv"));
        assert_eq!(p.facts.len(),12);assert_eq!(p.sources.len(),2);
        assert_eq!(Packet::from_json_slice(&encoded).unwrap(),p);
        let sidecar=validate_candidate(&p,&candidate(&p),&||false).unwrap();
        assert_eq!(sidecar.schema,SIDECAR_SCHEMA);
        assert_eq!(sidecar.observed_record_facts[0].recorded_value,100);
        assert!(!sidecar.apply_authority && !sidecar.current_source_eligibility_established
            && !sidecar.provider_execution_observed && !sidecar.physical_space_reclaimed);
    }
}
#[test]
fn private_record_changes_rebind_packet_without_leaking_the_changed_field(){
    let(m,e)=records(Kind::Png);let p=project(Kind::Png,&m,&e).unwrap();
    let mut changed:Value=serde_json::from_slice(&e).unwrap();
    changed["private_canary"]=json!("another private value");
    let q=project(Kind::Png,&m,&serde_json::to_vec(&changed).unwrap()).unwrap();
    assert_eq!(p.facts,q.facts);assert_ne!(p.packet_fingerprint,q.packet_fingerprint);
    assert!(validate_candidate(&q,&candidate(&p),&||false).is_err());
}
#[test]
fn mixed_marker_evidence_families_and_old_schema_relabeling_refuse(){
    let(m,_)=records(Kind::Png);let(_,e)=records(Kind::Svg);
    assert!(project(Kind::Png,&m,&e).is_err());
    let p=packet(Kind::Png);
    assert!(contracts::validate(Contract::ExplanationPacket,&p).is_err());
    assert!(contracts::validate(Contract::ExplanationPacketV2,&p).is_err());
}
#[test]
fn rehashed_forged_savings_membership_and_authority_do_not_pass(){
    for mutation in 0..5 {
        let mut p=packet(Kind::Png);
        match mutation {
            0=>p.facts[2].recorded_value+=1,
            1=>p.facts[7].recorded_value=1,
            2=>p.facts[0].record_id="report".into(),
            3=>p.facts[0].fact_id=p.facts[1].fact_id.clone(),
            _=>p.sources[0].schema_version="optiflow.video-candidate-artifact-set.v2".into(),
        }
        p.packet_fingerprint=packet_fingerprint(&p).unwrap();
        assert!(p.validate().is_err(),"{mutation}");
    }
}
#[test]
fn profile_precision_and_comparison_caps_do_not_inherit_a_larger_family(){
    let mut p=packet(Kind::Ffv1);
    p.sources[0].schema_version="optiflow.video-candidate-artifact-set.v1".into();
    p.sources[1].schema_version="optiflow.video-candidate-evidence.v1".into();
    p.facts[3].recorded_value=251;
    p.packet_fingerprint=packet_fingerprint(&p).unwrap();
    assert!(p.validate().is_err());
    let mut p=packet(Kind::Svg);
    p.facts[3].recorded_value=2;p.packet_fingerprint=packet_fingerprint(&p).unwrap();
    assert!(p.validate().is_err());
}
#[test]
fn citations_cannot_cross_packet_families_or_add_approval_facts(){
    let p=packet(Kind::Svg);let mut c=candidate(&p);
    c.observed_fact_ids=vec!["mp4_recorded_optimized_files".into()];
    assert!(validate_candidate(&p,&c,&||false).is_err());
    c=candidate(&p);c.questions[0].fact_ids=vec!["approved_for_release".into()];
    assert!(validate_candidate(&p,&c,&||false).is_err());
}
#[test]
fn disabled_and_cancelled_paths_open_no_missing_candidate(){
    let bad=Digest{algorithm:"invalid".into(),value:"invalid".into()};
    assert!(prepare(false,Kind::Png,Path::new("/missing"),&bad,&bad,&||true).unwrap().is_none());
    assert!(prepare(true,Kind::Png,Path::new("/missing"),&bad,&bad,&||true)
        .unwrap_err().to_string().contains("cancelled"));
    assert_eq!(packet_capability_version(PACKET_SCHEMA).unwrap(),"3.0.0");
    assert_eq!(packet_capability_version(super::super::PACKET_SCHEMA).unwrap(),"1.0.0");
    assert!(packet_capability_version("unrecognized").is_err());
}
#[test]
fn cli_requires_kind_and_both_independent_pins_without_source_mutation_flags(){
    use clap::Parser;
    let args=["optiflow","explain","prepare-artifact","--kind","png","--directory","r",
        "--marker-blake3","a","--evidence-blake3","b","--output","p"];
    assert!(crate::cli::Cli::try_parse_from(args).is_ok());
    assert!(crate::cli::Cli::try_parse_from(["optiflow","explain","prepare-artifact",
        "--kind","png","--directory","r","--marker-blake3","a","--output","p"]).is_err());
    let mut bad=args.to_vec();bad.push("--discard-originals");
    assert!(crate::cli::Cli::try_parse_from(bad).is_err());
}
