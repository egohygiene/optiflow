//! Read-only path-free projections of existing committed native candidate sets.
//! Artifact owners retain validation; no original, model or producer is run.
use super::*;
use crate::candidate_artifact;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};
pub const PACKET_SCHEMA: &str = "optiflow.explanation-packet.v3";
pub const SIDECAR_SCHEMA: &str = "optiflow.explanation-sidecar.v3";
const FRESHNESS: &str = "current_retained_candidate_bytes_and_pinned_records_only; originals_and_native_decode_not_reobserved";
const NAMES: [&str; 12] = [
    "candidate_recorded_source_bytes", "candidate_recorded_candidate_bytes",
    "candidate_recorded_encoded_bytes_saved", "candidate_recorded_comparison_units",
    "candidate_recorded_validation_succeeded", "candidate_quality_is_profile_limited",
    "candidate_current_originals_reobserved", "candidate_native_qualified",
    "candidate_physical_reclamation_established", "candidate_mutation_authority",
    "candidate_publication_authority", "candidate_semantics_approved",
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Png, Svg, Ffv1 }
impl Kind {
    pub fn parse(value: &str) -> Result<Self> {
        match value { "png"=>Ok(Self::Png),"svg"=>Ok(Self::Svg),"ffv1"=>Ok(Self::Ffv1),
            _=>anyhow::bail!("explicit png, svg or ffv1 candidate kind required") }
    }
    fn marker(self) -> &'static str {
        match self { Self::Png=>candidate_artifact::MARKER_NAME,
            Self::Svg=>"svg-candidate-artifact-set.json", Self::Ffv1=>crate::video_artifact::MARKER_NAME }
    }
    fn schemas(self, marker: &str, evidence: &str) -> bool {
        match self {
            Self::Png=>marker==candidate_artifact::SCHEMA && evidence==candidate_artifact::EVIDENCE_SCHEMA,
            Self::Svg=>marker==crate::svg_candidate::model::ARTIFACT_SCHEMA
                && evidence==crate::svg_candidate::model::EVIDENCE_SCHEMA,
            Self::Ffv1=>matches!((marker,evidence),
                ("optiflow.video-candidate-artifact-set.v1","optiflow.video-candidate-evidence.v1")|
                ("optiflow.video-candidate-artifact-set.v2","optiflow.video-candidate-evidence.v2")),
        }
    }
}
pub(super) fn omissions() -> Vec<String> {
    ["original_collection_and_external_origin_not_reobserved",
        "raw_paths_names_content_metadata_and_argv_omitted",
        "current_native_decode_and_human_quality_not_established",
        "profile_limited_recorded_validation_not_universal_quality",
        "physical_reclamation_unknown", "no_provider_or_model_execution",
        "no_plan_mutation_or_publication_authority"].into_iter().map(String::from).collect()
}
fn kind_for(marker: &str, evidence: &str) -> Result<Kind> {
    [Kind::Png,Kind::Svg,Kind::Ffv1].into_iter().find(|k|k.schemas(marker,evidence))
        .context("candidate marker/evidence profile differs")
}
pub(super) fn validate_packet(packet: &Packet) -> Result<()> {
    ensure!(packet.schema==PACKET_SCHEMA && packet.packet_fingerprint==packet_fingerprint(packet)?
        && packet.sources.len()==2 && packet.facts.len()==NAMES.len()
        && packet.omissions==omissions() && packet.source_freshness==FRESHNESS
        && !packet.physical_space_reclaimed && !packet.mutation_authority,
        "candidate explanation identity/scope differs");
    let marker=&packet.sources[0];let evidence=&packet.sources[1];
    ensure!(marker.record_id=="candidate_marker" && evidence.record_id=="candidate_evidence"
        && digest(&marker.digest) && digest(&evidence.digest)
        && (1..=16_384).contains(&marker.byte_count)
        && (1..=8_388_608).contains(&evidence.byte_count),
        "exact bounded candidate record pins required");
    let kind=kind_for(&marker.schema_version,&evidence.schema_version)?;
    let mut facts=BTreeMap::new();
    for fact in &packet.facts {
        ensure!(fact.record_id=="candidate_evidence" && NAMES.contains(&fact.fact_id.as_str())
            && facts.insert(fact.fact_id.as_str(),fact.recorded_value).is_none(),
            "candidate explanation fact foreign or duplicate");
    }
    ensure!(facts.len()==NAMES.len(),"complete candidate fact set required");
    let at=|name:&str|->Result<u64>{facts.get(name).copied().context("candidate fact absent")};
    let source=at(NAMES[0])?;let candidate=at(NAMES[1])?;
    let ceiling=match kind {
        Kind::Png=>16_777_216,Kind::Svg=>4_194_304,
        Kind::Ffv1 if marker.schema_version.ends_with(".v1")=>16_777_216,
        Kind::Ffv1=>134_217_728,
    };
    ensure!(source>candidate && candidate>0 && source<=ceiling
        && source.checked_sub(candidate)==Some(at(NAMES[2])?),
        "recorded candidate logical reduction differs");
    let units=at(NAMES[3])?;
    ensure!(match kind {Kind::Png=>units==1,Kind::Svg=>units==3,
        Kind::Ffv1 if marker.schema_version.ends_with(".v1")=>(1..=250).contains(&units),
        Kind::Ffv1=>(1..=3000).contains(&units)},
        "candidate comparison unit/profile differs");
    ensure!(at(NAMES[4])?==1 && at(NAMES[5])?==1,"profile-limited recorded validation required");
    for name in &NAMES[6..] {ensure!(at(name)?==0,"explanation cannot grant freshness, qualification or authority");}
    contracts::validate(Contract::ExplanationPacketV3,packet)
}
fn count(value:&Value,pointer:&str)->Result<u64>{
    value.pointer(pointer).and_then(Value::as_u64).context("candidate numeric fact absent")
}
fn project(kind:Kind,marker_bytes:&[u8],evidence_bytes:&[u8])->Result<Packet>{
    let marker:Value=serde_json::from_slice(marker_bytes)?;
    let evidence:Value=serde_json::from_slice(evidence_bytes)?;
    let marker_schema=marker["schema"].as_str().context("candidate marker schema absent")?;
    let evidence_schema=evidence["schema"].as_str().context("candidate evidence schema absent")?;
    ensure!(kind.schemas(marker_schema,evidence_schema),"selected candidate profile differs");
    let (source,candidate,saved,units)=match kind {
        Kind::Png=>(count(&evidence,"/source/content/logical_bytes")?,
            count(&evidence,"/candidate/content/logical_bytes")?,
            count(&evidence,"/encoded_logical_reduction_bytes")?,
            count(&evidence,"/validation/source_png/frames")?),
        Kind::Svg=>(count(&evidence,"/plan/source_bytes")?,count(&evidence,"/candidate_bytes")?,
            count(&evidence,"/encoded_logical_reduction_bytes")?,
            evidence["comparisons"].as_array().context("SVG comparisons absent")?.len() as u64),
        Kind::Ffv1=>(count(&evidence,"/source/content/logical_bytes")?,
            count(&evidence,"/candidate/content/logical_bytes")?,
            count(&evidence,"/encoded_bytes_saved")?,
            evidence.pointer("/validation/source_container/packets").and_then(Value::as_array)
                .context("FFV1 retained packet inventory absent")?.len() as u64),
    };
    let values=[source,candidate,saved,units,1,1,0,0,0,0,0,0];
    let mut packet=Packet{
        schema:PACKET_SCHEMA.into(),packet_fingerprint:Digest::blake3(b""),
        sources:vec![
            SourceIdentity{record_id:"candidate_marker".into(),schema_version:marker_schema.into(),
                digest:Digest::blake3(marker_bytes),byte_count:marker_bytes.len()as u64},
            SourceIdentity{record_id:"candidate_evidence".into(),schema_version:evidence_schema.into(),
                digest:Digest::blake3(evidence_bytes),byte_count:evidence_bytes.len()as u64}],
        facts:NAMES.into_iter().zip(values).map(|(name,value)|Fact{fact_id:name.into(),
            record_id:"candidate_evidence".into(),recorded_value:value}).collect(),
        omissions:omissions(),source_freshness:FRESHNESS.into(),
        physical_space_reclaimed:false,mutation_authority:false,
    };
    packet.packet_fingerprint=packet_fingerprint(&packet)?;
    validate_packet(&packet)?;
    Ok(packet)
}
/// Read only the selected committed set via its existing native owner. The
/// caller's two independent exact pins prevent adoption of rebound same-UUID
/// records. Native reader bounds/non-cooperative I/O remain, not atomic snapshots.
pub fn prepare(
    enabled:bool,kind:Kind,directory:&Path,expected_marker:&Digest,
    expected_evidence:&Digest,cancel:&impl Fn()->bool,
)->Result<Option<Packet>>{
    if !enabled{return Ok(None);}
    ensure!(!cancel() && digest(expected_marker) && digest(expected_evidence),
        "cancelled or invalid independently selected candidate pins");
    let root=candidate_artifact::open_directory(directory)?;
    candidate_artifact::require_private_root(&root)?;
    let marker=candidate_artifact::read_member(&root,kind.marker(),16_384)?;
    let evidence=candidate_artifact::read_member(&root,"evidence.json",8_388_608)?;
    ensure!(Digest::blake3(&marker)==*expected_marker && Digest::blake3(&evidence)==*expected_evidence,
        "candidate marker/evidence bytes differ from independent pins");
    ensure!(!cancel(),"candidate explanation cancelled");
    // No second validator: the existing owners check candidate bytes, schema,
    // exact membership, provenance joins and their profile's domain invariants.
    let manifest=match kind {
        Kind::Png=>{
            let inspected=candidate_artifact::inspect(directory);
            ensure!(inspected.status==candidate_artifact::Status::Committed,"PNG candidate not committed");
            serde_json::to_value(inspected.manifest.context("PNG marker missing")?)?
        }
        Kind::Svg=>{
            let name=directory.file_name().and_then(|v|v.to_str()).context("SVG set name missing")?;
            let id=uuid::Uuid::parse_str(name)?;
            ensure!(name==id.to_string(),"canonical SVG set UUID required");
            let parent=directory.parent().context("SVG set parent missing")?;
            let inspected=crate::svg_candidate::inspect(parent,id)?;
            ensure!(inspected.status=="committed","SVG candidate not committed");
            serde_json::to_value(inspected.manifest.context("SVG marker missing")?)?
        }
        Kind::Ffv1=>serde_json::to_value(crate::video_artifact::inspect(directory)?)?,
    };
    ensure!(!cancel() && manifest==serde_json::from_slice::<Value>(&marker)?
        && candidate_artifact::read_member(&root,kind.marker(),16_384)?==marker
        && candidate_artifact::read_member(&root,"evidence.json",8_388_608)?==evidence,
        "candidate record changed during owner readback");
    // Refuse namespace replacement after held-handle reads as well.
    let current=candidate_artifact::open_directory(directory)?;
    candidate_artifact::require_private_root(&current)?;
    ensure!(candidate_artifact::read_member(&current,kind.marker(),16_384)?==marker
        && candidate_artifact::read_member(&current,"evidence.json",8_388_608)?==evidence,
        "candidate record namespace changed");
    let packet=project(kind,&marker,&evidence)?;
    ensure!(!cancel(),"candidate explanation cancelled");
    Ok(Some(packet))
}
pub fn validate_current(
    kind:Kind,directory:&Path,expected_marker:&Digest,expected_evidence:&Digest,
    packet:&Packet,candidate:&Candidate,cancel:&impl Fn()->bool,
)->Result<Sidecar>{
    validate_packet(packet)?;
    ensure!(prepare(true,kind,directory,expected_marker,expected_evidence,cancel)?.as_ref()==Some(packet),
        "candidate packet differs from current pinned owner view");
    validate_candidate(packet,candidate,cancel)
}
#[cfg(test)]
mod tests;
