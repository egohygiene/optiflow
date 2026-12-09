//! Synthetic typed views test projection/citation logic, not native candidate qualification.
use super::*;
use crate::mp4_delivery::folder::Counts;
use serde_json::json;

fn comparison() -> Comparison {
    let pin = |s: &[u8]| EvidenceDigest {algorithm:"blake3-256".into(),value:blake3::hash(s).to_hex().to_string()};
    Comparison {
        schema:RECORD_SCHEMA.into(),request_digest:pin(b"request"),inventory_digest:pin(b"inventory"),
        state:"retained_complete".into(),
        counts:Counts {discovered_entries:3,files_seen:3,inspected_files:3,eligible_files:3,
            optimized_files:1,unchanged_files:1,failed_files:1,recorded_results:3,..Default::default()},
        entries:vec![],accepted_source_bytes:200,accepted_candidate_bytes:100,encoded_bytes_saved:100,
        reduction:None,last_report:None,continuation:"complete".into(),
        source_freshness:"originals not reobserved".into(),savings_scope:"accepted encoded subset only".into(),
        quality_review:"PRIVATE-CANARY /private/secret never forwarded".into(),
        native_qualified:false,physical_space_reclaimed:false,replacement_authority:false,upload_authority:false,
    }
}
pub(super) fn packet() -> Packet { project(&comparison()).unwrap() }
fn candidate(p: &Packet) -> Candidate {
    Candidate {
        schema:CANDIDATE_SCHEMA.into(),packet_fingerprint:p.packet_fingerprint.clone(),
        declared_identity:DeclaredIdentity {provider_id:"fake".into(),model_id:"synthetic".into(),
            runtime_revision:"no-inference".into(),profile_fingerprint:Digest::blake3(b"profile"),
            template_fingerprint:Digest::blake3(b"template"),
            output_schema_digest:Digest::blake3(include_bytes!("../../../schemas/explanation-candidate-v1.schema.json"))},
        observed_fact_ids:vec!["mp4_recorded_encoded_bytes_saved".into()],suggestions:vec![],
        questions:vec![Note {text:"Review the lossy candidate before selecting it.".into(),
            fact_ids:vec!["mp4_lossy_quality_review_required".into()]}],
    }
}
#[test]
fn path_free_packet_reports_accepted_subset_and_retained_outcomes() {
    let p=packet();
    let text=serde_json::to_string(&p).unwrap();
    assert!(!text.contains("PRIVATE-CANARY") && !text.contains("/private/secret"));
    assert_eq!(p.schema,PACKET_SCHEMA);
    assert_eq!(p.facts.len(),20);
    assert_eq!(p.facts.iter().find(|f|f.fact_id=="mp4_accepted_source_bytes").unwrap().recorded_value,200);
    assert_eq!(p.facts.iter().find(|f|f.fact_id=="mp4_recorded_encoded_bytes_saved").unwrap().recorded_value,100);
    assert!(!p.physical_space_reclaimed && !p.mutation_authority);
    assert_eq!(Packet::from_json_slice(&serde_json::to_vec(&p).unwrap()).unwrap(),p);
}
#[test]
fn advisory_keeps_exact_citations_without_claiming_quality_or_mutation() {
    let p=packet();
    let s=validate_candidate(&p,&candidate(&p),&||false).unwrap();
    assert_eq!(s.schema,SIDECAR_SCHEMA);
    assert_eq!(s.observed_record_facts[0].recorded_value,100);
    assert!(!s.apply_authority && !s.current_source_eligibility_established && !s.provider_execution_observed);
    assert!(s.semantic_grounding.contains("suggestion_meaning_unverified"));
}
#[test]
fn rebound_false_savings_counts_and_authority_are_refused() {
    for name in ["mp4_recorded_encoded_bytes_saved","mp4_recorded_results","mp4_native_qualified","mp4_replacement_authority"] {
        let mut p=packet();
        p.facts.iter_mut().find(|f|f.fact_id==name).unwrap().recorded_value+=1;
        p.packet_fingerprint=packet_fingerprint(&p).unwrap();
        assert!(p.validate().is_err(),"{name}");
    }
}
#[test]
fn foreign_missing_and_duplicate_facts_do_not_become_accepted() {
    for mutation in 0..3 {
        let mut p=packet();
        match mutation {
            0=>p.facts[0].record_id="report".into(),
            1=>{p.facts.pop();},
            _=>p.facts[0].fact_id=p.facts[1].fact_id.clone(),
        }
        p.packet_fingerprint=packet_fingerprint(&p).unwrap();
        assert!(p.validate().is_err());
    }
}
#[test]
fn new_packet_does_not_relabel_as_v1_or_admit_unknown_citations() {
    let p=packet();
    assert!(contracts::validate(Contract::ExplanationPacket,&p).is_err());
    let mut c=candidate(&p);
    c.observed_fact_ids=vec!["recorded_files".into()];
    assert!(validate_candidate(&p,&c,&||false).is_err());
    c=candidate(&p);c.packet_fingerprint=Digest::blake3(b"other");
    assert!(validate_candidate(&p,&c,&||false).is_err());
}
#[test]
fn disabled_and_cancelled_preparation_stop_before_missing_run_reads() {
    let pin=EvidenceDigest {algorithm:"invalid".into(),value:"invalid".into()};
    assert!(prepare_mp4_folder(false,Path::new("/synthetic/missing"),&pin,&pin,&||true).unwrap().is_none());
    assert!(prepare_mp4_folder(true,Path::new("/synthetic/missing"),&pin,&pin,&||true)
        .unwrap_err().to_string().contains("cancelled"));
}
#[test]
fn accepted_subset_empty_is_known_zero_without_unknown_quality_or_source_claims() {
    let mut c=comparison();
    c.counts.optimized_files=0;c.counts.recorded_results=2;
    c.accepted_source_bytes=0;c.accepted_candidate_bytes=0;c.encoded_bytes_saved=0;
    let p=project(&c).unwrap();
    assert_eq!(p.facts.iter().find(|f|f.fact_id=="mp4_recorded_encoded_bytes_saved").unwrap().recorded_value,0);
    assert!(p.source_freshness.contains("originals_and_current_native_decode_not_reobserved"));
    c.accepted_candidate_bytes=1;
    assert!(project(&c).is_err());
}
#[test]
fn optimization_cli_requires_run_pins_and_has_no_source_mutation_switch() {
    use clap::Parser;
    assert!(crate::cli::Cli::try_parse_from(["optiflow","explain","prepare-optimization",
        "--directory","r","--request-blake3","a","--inventory-blake3","b","--output","p"]).is_ok());
    assert!(crate::cli::Cli::try_parse_from(["optiflow","explain","prepare-optimization",
        "--directory","r","--output","p"]).is_err());
    assert!(crate::cli::Cli::try_parse_from(["optiflow","explain","prepare-optimization",
        "--directory","r","--request-blake3","a","--inventory-blake3","b","--output","p","--discard-originals"]).is_err());
}
