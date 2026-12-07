//! Explicit SVG candidate workflow; no source replacement or implicit tool installation.
use std::path::{Path, PathBuf};
use anyhow::{Context, Result, ensure};
use uuid::Uuid;
use super::{Execution, interruption_execution};
use crate::cli::SvgCandidateCommand;
use crate::configuration::EffectivePolicyV1;
use crate::domain::EvidenceDigest;
use crate::outcome::{Diagnostic, DiagnosticClassification, DiagnosticCode, DiagnosticImpact, DiagnosticSeverity};
use crate::signals::SignalState;
use crate::svg_candidate::{self, model::{Plan, Request}};

pub(super) fn run(command: SvgCandidateCommand, state: &Path, policy: &EffectivePolicyV1, signals: &SignalState) -> Execution {
    let current_policy = EvidenceDigest {
        algorithm: policy.fingerprints.evidence_policy.algorithm.clone(),
        value: policy.fingerprints.evidence_policy.value.clone(),
    };
    let result = (|| -> Result<serde_json::Value> {
        match command {
            SvgCandidateCommand::Plan(args) => {
                crate::record_io::preflight_new(&args.output)?;
                let raw = crate::record_io::read(&args.request, 1024 * 1024, signals)?;
                let value: serde_json::Value = serde_json::from_slice(&raw)?;
                crate::contracts::validate(crate::contracts::Contract::SvgCandidateRequest, &value)?;
                let request: Request = serde_json::from_slice(&raw)?;
                let plan = svg_candidate::plan(&request, &current_policy)?;
                ensure!(!signals.is_cancelled(), "SVG planning cancelled");
                crate::record_io::write_new(&args.output, &plan, 1024 * 1024)?;
                Ok(serde_json::to_value(plan)?)
            }
            SvgCandidateCommand::Produce(args) => {
                let raw = crate::record_io::read(&args.plan, 1024 * 1024, signals)?;
                let value: serde_json::Value = serde_json::from_slice(&raw)?;
                crate::contracts::validate(crate::contracts::Contract::SvgCandidatePlan, &value)?;
                let plan: Plan = serde_json::from_slice(&raw)?;
                ensure!(plan.effective_policy_fingerprint == current_policy, "SVG plan policy differs from effective policy");
                let root = private_root(state)?;
                Ok(serde_json::to_value(svg_candidate::produce(&plan, &root, || signals.is_cancelled())?)?)
            }
            SvgCandidateCommand::Status(args) | SvgCandidateCommand::Recover(args) => {
                let id = Uuid::parse_str(&args.id)?;
                ensure!(id.to_string() == args.id, "SVG set UUID must be canonical");
                let root = state.join("svg-candidates");
                // Both operations deliberately preserve incomplete work, including
                // a potentially active provider. Neither auto-promotes a staged marker.
                let inspection = svg_candidate::recover(&root, id)?;
                ensure!(inspection.status == "committed", "SVG set uncommitted: {}", inspection.detail);
                Ok(serde_json::to_value(inspection)?)
            }
        }
    })();
    match result {
        Ok(value) => Execution::success(&value),
        Err(_) if signals.is_cancelled() => interruption_execution(signals.current(), None),
        Err(error) => Execution::failure(Diagnostic::new(
            DiagnosticCode::CandidateValidationFailed, DiagnosticSeverity::Error,
            DiagnosticClassification::Input, DiagnosticImpact::BlocksCommand,
            format!("{error:#}"),
        )),
    }
}
fn private_root(state: &Path) -> Result<PathBuf> {
    #[cfg(unix)]
    {
        use rustix::fs::{Mode, mkdirat};
        let directory = crate::candidate_artifact::open_directory(state)?;
        crate::candidate_artifact::require_private_root(&directory)?;
        match mkdirat(&directory, "svg-candidates", Mode::RUSR | Mode::WUSR | Mode::XUSR) {
            Ok(()) => directory.sync_all()?,
            Err(error) if error == rustix::io::Errno::EXIST => {}
            Err(error) => return Err(error).context("cannot create private SVG candidate root"),
        }
        let root = state.join("svg-candidates");
        crate::candidate_artifact::validate_private_root(&root)?;
        Ok(root)
    }
    #[cfg(not(unix))]
    { let _ = state; anyhow::bail!("SVG candidates require Unix private source/artifact checks") }
}
