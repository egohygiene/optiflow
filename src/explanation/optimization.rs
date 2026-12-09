//! Path-free notes over existing reconciled MP4 folder evidence.
//! No encoder, original replacement, model call or mutation authority is added.
use super::*;
use crate::domain::EvidenceDigest;
use crate::mp4_delivery::folder::{self, Comparison};
use std::{collections::BTreeMap, path::Path};
pub const PACKET_SCHEMA: &str = "optiflow.explanation-packet.v2";
pub const SIDECAR_SCHEMA: &str = "optiflow.explanation-sidecar.v2";
const RECORD: &str = "mp4_folder_comparison";
const RECORD_SCHEMA: &str = "optiflow.mp4-folder-comparison.v1";
const FRESHNESS: &str = "reconciled_retained_candidate_subset_only; originals_and_current_native_decode_not_reobserved";
pub(super) fn omissions() -> Vec<String> {
    [
        "original_collection_and_external_origin_not_reobserved",
        "raw_paths_names_and_content_omitted",
        "current_native_decode_and_human_quality_not_established",
        "physical_reclamation_unknown",
        "no_provider_or_model_execution",
        "no_plan_approval_or_mutation",
    ].into_iter().map(String::from).collect()
}
fn native_pin(pin: &EvidenceDigest) -> bool {
    digest(&Digest { algorithm: pin.algorithm.clone(), value: pin.value.clone() })
}
pub(super) fn validate_packet(packet: &Packet) -> Result<()> {
    ensure!(packet.schema == PACKET_SCHEMA && packet.packet_fingerprint == packet_fingerprint(packet)?
        && packet.sources.len() == 1 && packet.facts.len() == 20 && packet.omissions == omissions()
        && packet.source_freshness == FRESHNESS && !packet.physical_space_reclaimed
        && !packet.mutation_authority, "optimization packet identity/scope differs");
    let source = &packet.sources[0];
    ensure!(source.record_id == RECORD && source.schema_version == RECORD_SCHEMA
        && digest(&source.digest) && (1..=16_777_216).contains(&source.byte_count),
        "bounded exact comparison snapshot required");
    let names = [
        "mp4_recorded_discovered_entries",
        "mp4_recorded_files_seen",
        "mp4_recorded_inspected_files",
        "mp4_recorded_eligible_files",
        "mp4_recorded_optimized_files",
        "mp4_recorded_unchanged_files",
        "mp4_recorded_unsupported_entries",
        "mp4_recorded_skipped_entries",
        "mp4_recorded_failed_files",
        "mp4_recorded_results",
        "mp4_recorded_pending_entries",
        "mp4_recorded_uncertain_attempts",
        "mp4_accepted_source_bytes",
        "mp4_accepted_candidate_bytes",
        "mp4_recorded_encoded_bytes_saved",
        "mp4_lossy_quality_review_required",
        "mp4_native_qualified",
        "mp4_current_originals_reobserved",
        "mp4_physical_reclamation_established",
        "mp4_replacement_authority",
    ];
    let mut facts = BTreeMap::new();
    for fact in &packet.facts {
        ensure!(fact.record_id == RECORD && names.contains(&fact.fact_id.as_str())
            && facts.insert(fact.fact_id.as_str(), fact.recorded_value).is_none(),
            "optimization fact missing, foreign or duplicate");
    }
    ensure!(facts.len() == names.len(), "complete optimization fact set required");
    let at = |name: &str| -> Result<u64> { facts.get(name).copied().context("optimization fact absent") };
    let source_bytes = at("mp4_accepted_source_bytes")?;
    let candidate_bytes = at("mp4_accepted_candidate_bytes")?;
    ensure!(source_bytes.checked_sub(candidate_bytes) == Some(at("mp4_recorded_encoded_bytes_saved")?),
        "accepted-subset savings arithmetic differs");
    let optimized = at("mp4_recorded_optimized_files")?;
    ensure!((optimized == 0 && source_bytes == 0 && candidate_bytes == 0)
        || (optimized > 0 && source_bytes > candidate_bytes && candidate_bytes > 0),
        "empty/accepted candidate subset differs");
    let mut completed = 0u64;
    for key in ["mp4_recorded_optimized_files", "mp4_recorded_unchanged_files",
        "mp4_recorded_unsupported_entries", "mp4_recorded_skipped_entries", "mp4_recorded_failed_files"] {
        completed = completed.checked_add(at(key)?).context("optimization outcome count overflow")?;
    }
    ensure!(completed == at("mp4_recorded_results")?, "optimization outcome accounting differs");
    ensure!(at("mp4_lossy_quality_review_required")? == 1
        && at("mp4_native_qualified")? == 0 && at("mp4_current_originals_reobserved")? == 0
        && at("mp4_physical_reclamation_established")? == 0 && at("mp4_replacement_authority")? == 0,
        "optimization explanation cannot grant qualification or authority");
    contracts::validate(Contract::ExplanationPacketV2, packet)
}
fn project(comparison: &Comparison) -> Result<Packet> {
    ensure!(comparison.schema == RECORD_SCHEMA && !comparison.native_qualified
        && !comparison.physical_space_reclaimed && !comparison.replacement_authority
        && !comparison.upload_authority, "unsupported comparison authority profile");
    // Canonical private comparison snapshot: only its identity/counts cross
    // into the model packet; entry paths/reasons/artifact locators do not.
    let bytes = serde_json::to_vec(&serde_json::to_value(comparison)?)?;
    ensure!(!bytes.is_empty() && bytes.len() <= 16_777_216, "comparison snapshot exceeds bound");
    let facts = [
        ("mp4_recorded_discovered_entries", comparison.counts.discovered_entries),
        ("mp4_recorded_files_seen", comparison.counts.files_seen),
        ("mp4_recorded_inspected_files", comparison.counts.inspected_files),
        ("mp4_recorded_eligible_files", comparison.counts.eligible_files),
        ("mp4_recorded_optimized_files", comparison.counts.optimized_files),
        ("mp4_recorded_unchanged_files", comparison.counts.unchanged_files),
        ("mp4_recorded_unsupported_entries", comparison.counts.unsupported_entries),
        ("mp4_recorded_skipped_entries", comparison.counts.skipped_entries),
        ("mp4_recorded_failed_files", comparison.counts.failed_files),
        ("mp4_recorded_results", comparison.counts.recorded_results),
        ("mp4_recorded_pending_entries", comparison.counts.pending_entries),
        ("mp4_recorded_uncertain_attempts", comparison.counts.uncertain_attempts),
        ("mp4_accepted_source_bytes", comparison.accepted_source_bytes),
        ("mp4_accepted_candidate_bytes", comparison.accepted_candidate_bytes),
        ("mp4_recorded_encoded_bytes_saved", comparison.encoded_bytes_saved),
        ("mp4_lossy_quality_review_required", 1),
        ("mp4_native_qualified", 0),
        ("mp4_current_originals_reobserved", 0),
        ("mp4_physical_reclamation_established", 0),
        ("mp4_replacement_authority", 0),
    ].into_iter().map(|(name, value)| Fact {
        fact_id: name.into(), record_id: RECORD.into(), recorded_value: value,
    }).collect();
    let mut packet = Packet {
        schema: PACKET_SCHEMA.into(), packet_fingerprint: Digest::blake3(b""),
        sources: vec![SourceIdentity { record_id: RECORD.into(), schema_version: RECORD_SCHEMA.into(),
            digest: Digest::blake3(&bytes), byte_count: bytes.len() as u64 }],
        facts, omissions: omissions(), source_freshness: FRESHNESS.into(),
        physical_space_reclaimed: false, mutation_authority: false,
    };
    packet.packet_fingerprint = packet_fingerprint(&packet)?;
    validate_packet(&packet)?;
    Ok(packet)
}

/// Existing owner readback rechecks retained journal/candidate identities and
/// never replays a producer or rescans originals. Pins must come from the
/// caller's chosen run. Cancellation surrounds the owner's own bounded read;
/// it cannot preempt that existing non-cooperative reader or blocked I/O.
pub fn prepare_mp4_folder(
    enabled: bool,
    directory: &Path,
    expected_request: &EvidenceDigest,
    expected_inventory: &EvidenceDigest,
    cancel: &impl Fn() -> bool,
) -> Result<Option<Packet>> {
    if !enabled { return Ok(None); }
    ensure!(!cancel() && native_pin(expected_request) && native_pin(expected_inventory),
        "cancelled or invalid independently selected MP4 comparison pins");
    let comparison = folder::comparison(directory)?;
    ensure!(!cancel(), "optimization explanation cancelled");
    ensure!(comparison.request_digest == *expected_request && comparison.inventory_digest == *expected_inventory,
        "MP4 comparison belongs to another selected run/inventory");
    let packet = project(&comparison)?;
    ensure!(!cancel(), "optimization explanation cancelled");
    Ok(Some(packet))
}
/// Re-derive the current owner view before accepting advisory citations.
/// A packet/model suggestion never approves source mutation or musical quality.
pub fn validate_current(
    directory: &Path,
    expected_request: &EvidenceDigest,
    expected_inventory: &EvidenceDigest,
    packet: &Packet,
    candidate: &Candidate,
    cancel: &impl Fn() -> bool,
) -> Result<Sidecar> {
    validate_packet(packet)?;
    ensure!(prepare_mp4_folder(true, directory, expected_request, expected_inventory, cancel)?.as_ref() == Some(packet),
        "optimization packet differs from current retained owner view");
    validate_candidate(packet, candidate, cancel)
}
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) fn test_packet() -> Packet { tests::packet() }
