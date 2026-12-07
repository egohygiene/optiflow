//! Closed source-preserving SVG candidate contracts.
use serde::{Deserialize, Serialize};
use crate::domain::{EvidenceDigest, NativePath};
use crate::png_production::SourceSnapshot;

pub const PROFILE: &str = "optiflow.svg-static-preserve.v1";
pub const REQUEST_SCHEMA: &str = "optiflow.svg-candidate-request.v1";
pub const PLAN_SCHEMA: &str = "optiflow.svg-candidate-plan.v1";
pub const EVIDENCE_SCHEMA: &str = "optiflow.svg-candidate-evidence.v1";
pub const ARTIFACT_SCHEMA: &str = "optiflow.svg-candidate-artifact-set.v1";
pub const POLICY: &[u8] = include_bytes!("../../assets/svg/policy.json");
pub const DRIVER: &[u8] = include_bytes!("../../assets/svg/svgo-driver.mjs");
pub const WIDTHS: [u32; 3] = [64, 256, 1024];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilePin {
    pub path: NativePath,
    /// Operator declaration, checked against the complete observed file.
    /// This is not asserted to be an upstream publisher checksum.
    pub blake3: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutablePin {
    pub file: FilePin,
    pub version_output: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tools {
    pub node: ExecutablePin,
    pub svgo_bundle: FilePin,
    pub resvg: ExecutablePin,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub source_bytes: usize,
    pub candidate_bytes: usize,
    pub render_png_bytes: usize,
    pub decoded_render_bytes: usize,
    pub provider_binary_bytes: usize,
    pub bundle_bytes: usize,
    pub elapsed_ms: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            source_bytes: 4 * 1024 * 1024,
            candidate_bytes: 4 * 1024 * 1024,
            render_png_bytes: 16 * 1024 * 1024,
            decoded_render_bytes: 32 * 1024 * 1024,
            provider_binary_bytes: 64 * 1024 * 1024,
            bundle_bytes: 16 * 1024 * 1024,
            elapsed_ms: 30_000,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub profile: String,
    pub source: NativePath,
    pub tools: Tools,
    pub limits: Limits,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SvgFacts {
    pub width: f64,
    pub height: f64,
    pub view_box: [f64; 4],
    pub nodes: usize,
    pub ids: Vec<String>,
    pub references: Vec<String>,
    /// All semantic element names, namespace bindings, attributes, comments
    /// and meaningful text. Only formatting-only inter-element whitespace is omitted.
    pub semantic_blake3: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema: String,
    pub request: Request,
    pub source_snapshot: SourceSnapshot,
    pub source_blake3: String,
    pub source_bytes: usize,
    pub source_facts: SvgFacts,
    pub effective_policy_fingerprint: EvidenceDigest,
    pub optimizer_policy_blake3: String,
    pub driver_blake3: String,
    /// Computed with this field empty; no clock or random identifier enters the binding.
    pub fingerprint: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenderComparison {
    pub requested_width: u32,
    pub width: u32,
    pub height: u32,
    pub decoded_samples_blake3: String,
    pub source_png_blake3: String,
    pub candidate_png_blake3: String,
    pub max_channel_difference: u8,
    pub differing_pixels: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub schema: String,
    pub set_id: String,
    pub plan: Plan,
    pub source_after: SourceSnapshot,
    pub candidate_blake3: String,
    pub candidate_bytes: usize,
    pub candidate_facts: SvgFacts,
    pub comparisons: Vec<RenderComparison>,
    pub encoded_logical_reduction_bytes: u64,
    pub physical_savings_bytes: Option<u64>,
    pub elapsed_ms: u64,
    pub provider_rss_bytes: Option<u64>,
    pub provider_temporary_peak_bytes: Option<u64>,
    pub provider_work_directory_removed: bool,
    pub source_mutated: bool,
    pub tool_identity_rechecked: bool,
    pub validation_scope: String,
}
pub fn digest(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}
