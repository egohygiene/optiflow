//! Optional source-preserving SVG candidates, independent of source replacement.
//! Current source is unqualified until authored controls run on native hosts.
pub mod model;
mod artifact;
mod providers;
pub mod validation;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::Instant;
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use uuid::Uuid;
use crate::contracts::{self, Contract};
use crate::domain::EvidenceDigest;
use crate::png_production::{read_source, recheck_source};
use crate::png_validation::{ByteValidationLimits, validate_png_source};
use model::{Evidence, Limits, Plan, RenderComparison, Request, DRIVER, POLICY, PROFILE, WIDTHS, digest};
pub use artifact::Inspection;

#[derive(Debug, Serialize)]
pub struct Receipt {
    pub set_id: String,
    pub directory: crate::domain::NativePath,
    pub encoded_logical_reduction_bytes: u64,
    pub physical_savings_bytes: Option<u64>,
}
fn check_limits(limits: Limits) -> Result<()> {
    let actual = serde_json::to_value(limits)?;
    let ceilings = serde_json::to_value(Limits::default())?;
    for (name, cap) in ceilings.as_object().context("invalid internal SVG ceilings")? {
        let value = actual.get(name).and_then(serde_json::Value::as_u64).context("invalid SVG limit")?;
        ensure!(value > 0 && value <= cap.as_u64().unwrap_or(0), "SVG limit {name} exceeds supported ceiling");
    }
    Ok(())
}
fn valid_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn fingerprint(plan: &Plan) -> Result<String> {
    let mut unbound = plan.clone();
    unbound.fingerprint.clear();
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"optiflow.svg-candidate-plan.v1\0");
    hasher.update(&serde_json::to_vec(&unbound)?);
    Ok(hasher.finalize().to_hex().to_string())
}
/// Plan reads declared files only. It launches no provider and writes no source.
pub fn plan(request: &Request, policy: &EvidenceDigest) -> Result<Plan> {
    contracts::validate(Contract::SvgCandidateRequest, request)?;
    ensure!(request.schema == model::REQUEST_SCHEMA && request.profile == PROFILE, "unsupported SVG request/profile");
    check_limits(request.limits)?;
    ensure!(policy.algorithm == "blake3-256" && valid_hash(&policy.value), "invalid effective policy fingerprint");
    let source = providers::path(&request.source)?;
    let (bytes, source_snapshot) = read_source(&source, request.limits.source_bytes)?;
    let source_facts = validation::inspect(&bytes)?;
    ensure!((1024.0 * source_facts.height / source_facts.width).ceil() * 1024.0 * 4.0
        <= request.limits.decoded_render_bytes as f64, "comparison exceeds configured decoded ceiling");
    providers::verify(&request.tools, request.limits)?;
    let mut planned = Plan {
        schema: model::PLAN_SCHEMA.to_owned(), request: request.clone(),
        source_snapshot, source_blake3: digest(&bytes), source_bytes: bytes.len(), source_facts,
        effective_policy_fingerprint: policy.clone(), optimizer_policy_blake3: digest(POLICY),
        driver_blake3: digest(DRIVER), fingerprint: String::new(),
    };
    planned.fingerprint = fingerprint(&planned)?;
    contracts::validate(Contract::SvgCandidatePlan, &planned)?;
    Ok(planned)
}
pub(crate) fn check_plan(plan: &Plan) -> Result<()> {
    contracts::validate(Contract::SvgCandidatePlan, plan)?;
    ensure!(plan.schema == model::PLAN_SCHEMA && plan.request.schema == model::REQUEST_SCHEMA
        && plan.request.profile == PROFILE, "unsupported SVG plan/profile");
    check_limits(plan.request.limits)?;
    ensure!((1024.0 * plan.source_facts.height / plan.source_facts.width).ceil() * 1024.0 * 4.0
        <= plan.request.limits.decoded_render_bytes as f64, "frozen SVG comparison exceeds configured decoded ceiling");
    ensure!(plan.fingerprint == fingerprint(plan)?, "SVG plan fingerprint mismatch");
    ensure!(plan.optimizer_policy_blake3 == digest(POLICY) && plan.driver_blake3 == digest(DRIVER),
        "SVG plan selects another optimizer policy/driver");
    ensure!(plan.effective_policy_fingerprint.algorithm == "blake3-256"
        && valid_hash(&plan.effective_policy_fingerprint.value), "invalid SVG plan policy digest");
    Ok(())
}
/// Produce only a separate, host-validated candidate. No apply authority exists.
pub fn produce(plan: &Plan, root: &Path, cancelled: impl Fn() -> bool) -> Result<Receipt> {
    let started = Instant::now();
    check_plan(plan)?;
    let limits = plan.request.limits;
    providers::guard(started, limits, &cancelled)?;
    crate::candidate_artifact::validate_private_root(root)?;
    let source = providers::path(&plan.request.source)?;
    let (source_bytes, before) = read_source(&source, limits.source_bytes)?;
    ensure!(before == plan.source_snapshot && source_bytes.len() == plan.source_bytes
        && digest(&source_bytes) == plan.source_blake3, "SVG source differs from frozen plan");
    ensure!(validation::inspect(&source_bytes)? == plan.source_facts, "SVG source facts differ from frozen plan");
    let bundle = providers::verify(&plan.request.tools, limits)?;
    let id = Uuid::now_v7();
    (|| -> Result<Receipt> {
        let work = providers::Work::create(root, id, &bundle)?;
        providers::versions(&plan.request.tools, &work.path, started, limits, &cancelled)?;
        let candidate = providers::optimize(&plan.request.tools, &source_bytes, &work.path, started, limits, &cancelled)?;
        ensure!(!candidate.is_empty() && candidate.len() < source_bytes.len(), "SVG candidate is not strictly smaller");
        let candidate_facts = validation::inspect(&candidate)?;
        validation::compare(&plan.source_facts, &candidate_facts)?;
        let mut comparisons = Vec::new();
        for width in WIDTHS {
            let original_png = providers::render(&plan.request.tools, &source_bytes, width, &work.path, started, limits, &cancelled)?;
            let optimized_png = providers::render(&plan.request.tools, &candidate, width, &work.path, started, limits, &cancelled)?;
            comparisons.push(compare_render(&original_png, &optimized_png, width,
                expected_height(&plan.source_facts, width), limits)?);
        }
        providers::verify_work(&plan.request.tools, &work.path, limits)?;
        work.cleanup()?;
        let source_after = recheck_source(&source, limits.source_bytes, &before, &source_bytes)?;
        providers::verify(&plan.request.tools, limits)?;
        providers::guard(started, limits, &cancelled)?;
        let evidence = Evidence {
            schema: model::EVIDENCE_SCHEMA.to_owned(), set_id: id.to_string(), plan: plan.clone(),
            source_after, candidate_blake3: digest(&candidate), candidate_bytes: candidate.len(),
            candidate_facts, comparisons,
            encoded_logical_reduction_bytes: (source_bytes.len() - candidate.len()) as u64,
            physical_savings_bytes: None, elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            provider_rss_bytes: None, provider_temporary_peak_bytes: None,
            provider_work_directory_removed: true, source_mutated: false, tool_identity_rechecked: true,
            validation_scope: "exact-structural-preservation-and-resvg-0.45.1-rgba-at-64-256-1024-widths".to_owned(),
        };
        let directory = artifact::publish(root, id, &candidate, &evidence, || {
            providers::guard(started, limits, &cancelled)?;
            recheck_source(&source, limits.source_bytes, &before, &source_bytes)?;
            providers::verify(&plan.request.tools, limits)?;
            providers::guard(started, limits, &cancelled)?;
            Ok(())
        })?;
        Ok(Receipt {
            set_id: id.to_string(), directory: crate::domain::NativePath::from_path(&directory),
            encoded_logical_reduction_bytes: evidence.encoded_logical_reduction_bytes,
            physical_savings_bytes: None,
        })
    })().with_context(|| format!("SVG attempt {id} refused; original is never replaced; inspect retained work if present"))
}
fn expected_height(facts: &model::SvgFacts, width: u32) -> u32 {
    ((facts.height as f32 * width as f32 / facts.width as f32).round() as u32).max(1)
}
fn compare_render(a: &[u8], b: &[u8], width: u32, height: u32, limits: Limits) -> Result<RenderComparison> {
    let bytes = ByteValidationLimits {
        source_bytes: limits.render_png_bytes, candidate_bytes: limits.render_png_bytes,
        decoded_bytes_per_image: limits.decoded_render_bytes,
        decoder_allocation_bytes: limits.decoded_render_bytes, chunks_per_image: 256,
    };
    let original = validate_png_source(a, bytes).map_err(|e| anyhow::anyhow!("source render PNG refused: {e:?}"))?;
    let candidate = validate_png_source(b, bytes).map_err(|e| anyhow::anyhow!("candidate render PNG refused: {e:?}"))?;
    ensure!(original.width == width && candidate.width == width
        && original.height == height && candidate.height == height && original.color_type == candidate.color_type
        && original.bit_depth == candidate.bit_depth
        && original.decoded_samples_digest == candidate.decoded_samples_digest,
        "independent SVG rendering differs at requested width {width}");
    Ok(RenderComparison {
        requested_width: width, width: original.width, height: original.height,
        decoded_samples_blake3: original.decoded_samples_digest.value,
        source_png_blake3: digest(a), candidate_png_blake3: digest(b),
        max_channel_difference: 0, differing_pixels: 0,
    })
}
pub(crate) fn check_evidence(evidence: &Evidence, candidate: &[u8]) -> Result<()> {
    contracts::validate(Contract::SvgCandidateEvidence, evidence)?;
    check_plan(&evidence.plan)?;
    ensure!(evidence.schema == model::EVIDENCE_SCHEMA && evidence.set_id == Uuid::parse_str(&evidence.set_id)?.to_string(),
        "invalid SVG evidence identity");
    ensure!(evidence.source_after == evidence.plan.source_snapshot && !evidence.source_mutated
        && evidence.tool_identity_rechecked && evidence.provider_work_directory_removed,
        "SVG source stability/tool/cleanup evidence is incomplete");
    ensure!(candidate.len() == evidence.candidate_bytes && digest(candidate) == evidence.candidate_blake3
        && candidate.len() < evidence.plan.source_bytes
        && candidate.len() <= evidence.plan.request.limits.candidate_bytes,
        "SVG candidate bytes or reduction disagree");
    ensure!(evidence.encoded_logical_reduction_bytes == (evidence.plan.source_bytes - candidate.len()) as u64
        && evidence.physical_savings_bytes.is_none() && evidence.provider_rss_bytes.is_none()
        && evidence.provider_temporary_peak_bytes.is_none(), "unsupported SVG savings/resource claims");
    ensure!(evidence.elapsed_ms <= evidence.plan.request.limits.elapsed_ms, "SVG elapsed budget exceeded");
    let facts = validation::inspect(candidate)?;
    ensure!(facts == evidence.candidate_facts, "SVG candidate facts disagree");
    validation::compare(&evidence.plan.source_facts, &facts)?;
    ensure!(evidence.comparisons.len() == WIDTHS.len(), "SVG rendering comparison is incomplete");
    for (comparison, width) in evidence.comparisons.iter().zip(WIDTHS) {
        ensure!(comparison.requested_width == width && comparison.width == width
            && comparison.height == expected_height(&evidence.plan.source_facts, width)
            && comparison.max_channel_difference == 0 && comparison.differing_pixels == 0
            && valid_hash(&comparison.decoded_samples_blake3) && valid_hash(&comparison.source_png_blake3)
            && valid_hash(&comparison.candidate_png_blake3), "SVG rendering comparison is invalid");
    }
    ensure!(evidence.validation_scope == "exact-structural-preservation-and-resvg-0.45.1-rgba-at-64-256-1024-widths",
        "unknown SVG validation scope");
    Ok(())
}
pub fn inspect(root: &Path, id: Uuid) -> Result<Inspection> { artifact::inspect(root, id) }
pub fn recover(root: &Path, id: Uuid) -> Result<Inspection> { artifact::recover(root, id) }
