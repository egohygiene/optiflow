//! Pure, explicit encoder/container selection. Supplied evidence is a reference,
//! not an authenticated qualification or permission to invoke a provider.
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use crate::domain::EvidenceDigest;
use crate::mp4_delivery::{digest, planning::valid_digest};

pub const REQUEST_SCHEMA: &str = "optiflow.media-backend-request.v1";
pub const PLAN_SCHEMA: &str = "optiflow.media-backend-plan.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backend { Software, MediaCodec, VideoToolbox, Nvenc, Qsv, Vaapi }
impl Backend {
    pub fn encoder(self) -> &'static str {
        match self {
            Self::Software => "libx264", Self::MediaCodec => "h264_mediacodec",
            Self::VideoToolbox => "h264_videotoolbox", Self::Nvenc => "h264_nvenc",
            Self::Qsv => "h264_qsv", Self::Vaapi => "h264_vaapi",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerPath { DirectMp4, StagedMpegTsToMp4 }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PixelFormat { Yuv420p, Nv12 }
impl PixelFormat {
    pub fn argument(self) -> &'static str {
        match self { Self::Yuv420p => "yuv420p", Self::Nv12 => "nv12" }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub content_digest: EvidenceDigest,
    pub build_digest: EvidenceDigest,
    pub version: String,
    pub host_os: String,
    pub host_architecture: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub backend: Backend,
    pub container: ContainerPath,
    pub pixel_format: PixelFormat,
    pub width: u32,
    pub height: u32,
    pub width_alignment: u32,
    pub height_alignment: u32,
}
impl Profile {
    pub fn validate(&self) -> Result<()> {
        for value in [self.width_alignment, self.height_alignment] {
            ensure!((2..=256).contains(&value) && value.is_power_of_two(),
                "media backend requires explicit power-of-two alignment in 2..256");
        }
        ensure!((2..=8192).contains(&self.width) && (2..=8192).contains(&self.height)
            && self.width.is_multiple_of(self.width_alignment)
            && self.height.is_multiple_of(self.height_alignment),
            "media dimensions must satisfy explicit alignment; no implicit resize");
        if self.backend == Backend::Software {
            ensure!(self.container == ContainerPath::DirectMp4 && self.pixel_format == PixelFormat::Yuv420p,
                "software preparation currently admits only direct MP4/yuv420p");
        }
        if self.container == ContainerPath::StagedMpegTsToMp4 {
            ensure!(self.backend == Backend::MediaCodec && self.pixel_format == PixelFormat::Nv12,
                "staged TS/remux is only a declared MediaCodec/NV12 experiment");
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceStage {
    CompiledListed, Initialized, SampleOperational,
    IndependentlyDecoded, PerceptuallyReviewed, ContainerCompatible,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceReference {
    pub stage: EvidenceStage,
    pub subject_digest: EvidenceDigest,
    pub record_digest: EvidenceDigest,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub provider: Provider,
    pub requested: Profile,
    /// None refuses unavailable hardware. Some explicitly declares the complete
    /// software fallback, including changed pixel/container/alignment policy.
    pub software_fallback: Option<Profile>,
    pub evidence: Vec<EvidenceReference>,
}
impl Request {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() <= 32_768, "media backend request exceeds 32 KiB");
        let value: serde_json::Value = serde_json::from_slice(bytes)?;
        ensure!(value.is_object() && value["provider"].is_object() && value["requested"].is_object()
            && value["evidence"].is_array(), "media backend request requires object records");
        for item in value["evidence"].as_array().into_iter().flatten() {
            ensure!(item.is_object(), "media evidence must use object records");
        }
        if let Some(fallback) = value.get("software_fallback") {
            ensure!(fallback.is_null() || fallback.is_object(), "media fallback must be an object or null");
        }
        crate::contracts::validate(crate::contracts::Contract::MediaBackendRequest, &value)?;
        // Original bytes retain duplicate typed-field refusal.
        let request: Self = serde_json::from_slice(bytes)?;
        request.validate()?;
        Ok(request)
    }
    pub fn subject_digest(&self) -> Result<EvidenceDigest> {
        digest(&(&self.provider, &self.requested))
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(self.schema == REQUEST_SCHEMA, "unknown media backend request");
        for pin in [&self.provider.content_digest, &self.provider.build_digest] { valid_digest(pin)?; }
        for value in [&self.provider.version, &self.provider.host_os, &self.provider.host_architecture] {
            ensure!(!value.is_empty() && value.len() <= 128
                && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b)),
                "portable nonsecret provider identity required");
        }
        self.requested.validate()?;
        if let Some(fallback) = &self.software_fallback {
            fallback.validate()?;
            ensure!(self.requested.backend != Backend::Software && fallback.backend == Backend::Software
                && fallback.width == self.requested.width && fallback.height == self.requested.height,
                "fallback must explicitly select same-size software; no geometry fallback");
        }
        ensure!(self.evidence.len() <= 6, "bounded media evidence references required");
        let subject = self.subject_digest()?;
        let mut stages = std::collections::BTreeSet::new();
        for reference in &self.evidence {
            valid_digest(&reference.subject_digest)?;
            valid_digest(&reference.record_digest)?;
            ensure!(reference.subject_digest == subject && stages.insert(reference.stage),
                "media evidence subject rebound or stage duplicated");
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Payload {
    pub request: Request,
    pub subject_digest: EvidenceDigest,
    pub effective_profile: Option<Profile>,
    pub effective_encoder: Option<String>,
    pub selection: String,
    pub reason: String,
    pub evidence_origin: String,
    pub automatic_retry: bool,
    pub post_invocation_fallback: bool,
    pub provider_invoked: bool,
    pub native_qualified: bool,
    pub execution_authority: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema: String,
    pub plan_digest: EvidenceDigest,
    pub payload: Payload,
}
/// Deterministic preparation only. Hardware references cannot promote the
/// currently unqualified hardware runner. Explicit software fallback happens
/// here, before any provider invocation, and is visible in the effective plan.
pub fn resolve(request: &Request) -> Result<Plan> {
    request.validate()?;
    let (effective, selection, reason) = if request.requested.backend == Backend::Software {
        (Some(request.requested.clone()), "prepared", "explicit_software_candidate_path")
    } else if let Some(fallback) = &request.software_fallback {
        (Some(fallback.clone()), "prepared_with_explicit_fallback", "hardware_runner_unqualified; explicit_prelaunch_software_only")
    } else {
        (None, "unavailable", "hardware_runner_unqualified; no_implicit_fallback")
    };
    let payload = Payload {
        request: request.clone(), subject_digest: request.subject_digest()?,
        effective_encoder: effective.as_ref().map(|p| p.backend.encoder().into()),
        effective_profile: effective, selection: selection.into(), reason: reason.into(),
        evidence_origin: "caller_supplied_unverified_references; stages_do_not_imply_each_other".into(),
        automatic_retry: false, post_invocation_fallback: false, provider_invoked: false,
        native_qualified: false, execution_authority: false,
    };
    let plan = Plan { schema: PLAN_SCHEMA.into(), plan_digest: digest(&payload)?, payload };
    crate::contracts::validate(crate::contracts::Contract::MediaBackendPlan, &plan)?;
    Ok(plan)
}
impl Plan {
    pub fn validate(&self) -> Result<()> {
        ensure!(self == &resolve(&self.payload.request)?, "media backend plan changed");
        Ok(())
    }
}
#[cfg(test)]
mod tests;
