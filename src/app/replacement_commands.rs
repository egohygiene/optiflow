use super::Execution;
use crate::execution::replacement::{self, Approval, Limits, ReplacementPlan, transaction};
use crate::outcome::{
    Diagnostic, DiagnosticClassification, DiagnosticCode, DiagnosticImpact, DiagnosticSeverity,
};
use crate::{cli::ReplacementCommand, configuration::EffectivePolicyV1, signals::SignalState};
use anyhow::Result;
use std::path::Path;
pub(super) fn run(
    command: ReplacementCommand,
    state: &Path,
    policy: &EffectivePolicyV1,
    signals: &SignalState,
) -> Execution {
    let mutation = matches!(
        &command,
        ReplacementCommand::Apply(_)
            | ReplacementCommand::Restore(_)
            | ReplacementCommand::ApplyVideo(_)
            | ReplacementCommand::RestoreVideo(_)
            | ReplacementCommand::Finalize(_)
    );
    if mutation && let Err(e) = transaction::require_qualification() {
        return Execution::failure(Diagnostic::new(
            DiagnosticCode::ExecutionUnsupported,
            DiagnosticSeverity::Error,
            DiagnosticClassification::Capability,
            DiagnosticImpact::BlocksCommand,
            e.to_string(),
        ));
    }
    let outcome = (|| -> Result<serde_json::Value> {
        let read_plan = |path: &Path| {
            ReplacementPlan::from_json_slice(&crate::record_io::read(path, 4_194_304, signals)?)
        };
        match command {
            ReplacementCommand::FinalizePreview(a)=>{
                let plan=read_plan(&a.plan)?;
                let approval=Approval::from_json_slice(&crate::record_io::read(&a.approval,16_384,signals)?,&plan)?;
                let value=replacement::finalization::preview(&plan,&approval,&policy.fingerprints.evidence_policy.value,signals)?;
                crate::record_io::write_new(&a.output,&value,65_536)?;
                Ok(serde_json::to_value(value)?)
            }
            ReplacementCommand::AuthorizeFinalization(a)=>{
                let preview=replacement::finalization::Preview::from_json_slice(&crate::record_io::read(&a.preview,65_536,signals)?)?;
                let value=replacement::finalization::authorize(&preview,&a.fingerprint,a.approved_by)?;
                crate::record_io::write_new(&a.output,&value,16_384)?;
                Ok(serde_json::to_value(value)?)
            }
            ReplacementCommand::Finalize(a)=>{
                let plan=read_plan(&a.plan)?;
                let approval=Approval::from_json_slice(&crate::record_io::read(&a.approval,16_384,signals)?,&plan)?;
                let preview=replacement::finalization::Preview::from_json_slice(&crate::record_io::read(&a.preview,65_536,signals)?)?;
                let authorization=replacement::finalization::Authorization::from_json_slice(&crate::record_io::read(&a.authorization,16_384,signals)?)?;
                Ok(serde_json::to_value(replacement::finalization::commit(&plan,&approval,&preview,&authorization,
                    &policy.fingerprints.evidence_policy.value,signals)?)?)
            }
            ReplacementCommand::PlanVideo(a) => {
                let request = crate::execution::video_replacement::live::Request::from_json_slice(
                    &crate::record_io::read(&a.request, 4_194_304, signals)?,
                )?;
                let p = crate::execution::video_replacement::transaction::prepare(
                    request,
                    a.reserve_bytes,
                    1_048_576,
                )?;
                crate::record_io::write_new(&a.output, &p, 4_194_304)?;
                Ok(serde_json::to_value(p)?)
            }
            ReplacementCommand::ApproveVideo(a) => {
                let p = crate::execution::video_replacement::transaction::Plan::from_json_slice(
                    &crate::record_io::read(&a.plan, 4_194_304, signals)?,
                )?;
                let approval =
                    crate::execution::video_replacement::transaction::approve(&p, a.approved_by)?;
                crate::record_io::write_new(&a.output, &approval, 16_384)?;
                Ok(serde_json::to_value(approval)?)
            }
            ReplacementCommand::StatusVideo(a) => {
                let p = crate::execution::video_replacement::transaction::Plan::from_json_slice(
                    &crate::record_io::read(&a.plan, 4_194_304, signals)?,
                )?;
                Ok(serde_json::to_value(
                    crate::execution::video_replacement::transaction::status(&p)?,
                )?)
            }
            ReplacementCommand::ApplyVideo(a) => {
                let p = crate::execution::video_replacement::transaction::Plan::from_json_slice(
                    &crate::record_io::read(&a.plan, 4_194_304, signals)?,
                )?;
                let approval =
                    crate::execution::video_replacement::transaction::Approval::from_json_slice(
                        &crate::record_io::read(&a.approval, 16_384, signals)?,
                        &p,
                    )?;
                Ok(serde_json::to_value(
                    crate::execution::video_replacement::transaction::apply(
                        &p, &approval, signals,
                    )?,
                )?)
            }
            ReplacementCommand::RestoreVideo(a) => {
                let p = crate::execution::video_replacement::transaction::Plan::from_json_slice(
                    &crate::record_io::read(&a.plan, 4_194_304, signals)?,
                )?;
                let approval =
                    crate::execution::video_replacement::transaction::Approval::from_json_slice(
                        &crate::record_io::read(&a.approval, 16_384, signals)?,
                        &p,
                    )?;
                crate::execution::video_replacement::transaction::restore(&p, &approval, signals)?;
                Ok(serde_json::json!({"status":"restored","plan_fingerprint":p.fingerprint}))
            }
            ReplacementCommand::ValidateVideo(a) => {
                crate::record_io::preflight_new(&a.output)?;
                let request = crate::execution::video_replacement::live::Request::from_json_slice(
                    &crate::record_io::read(&a.request, 4_194_304, signals)?,
                )?;
                let validated =
                    crate::execution::video_replacement::live::validate(&request, signals)?;
                validated.recheck(signals)?;
                crate::record_io::write_new(&a.output, validated.record(), 4_194_304)?;
                Ok(serde_json::to_value(validated.record())?)
            }
            ReplacementCommand::ReviewVideo(a) => {
                let review = crate::execution::video_replacement::review(
                    &a.source,
                    &a.candidate_set,
                    &a.artifact_schema,
                    state,
                    &a.retention,
                    &a.video_policy,
                    signals,
                )?;
                crate::record_io::write_new(&a.output, &review, 4_194_304)?;
                Ok(serde_json::to_value(review)?)
            }
            ReplacementCommand::Review(a) => {
                let p = replacement::review_png(
                    &a.source,
                    &a.candidate_set,
                    state,
                    &a.retention,
                    &policy.fingerprints.evidence_policy.value,
                    Limits {
                        maximum_file_bytes: a.maximum_file_bytes,
                        free_space_reserve_bytes: a.reserve_bytes,
                        journal_budget_bytes: 1_048_576,
                    },
                    signals,
                )?;
                crate::record_io::write_new(&a.output, &p, 4_194_304)?;
                Ok(serde_json::to_value(p)?)
            }
            ReplacementCommand::Approve(a) => {
                let p = read_plan(&a.plan)?;
                let approval = replacement::approve(&p, a.approved_by)?;
                crate::record_io::write_new(&a.output, &approval, 16_384)?;
                Ok(serde_json::to_value(approval)?)
            }
            ReplacementCommand::Status(a) => Ok(serde_json::to_value(transaction::status(
                &read_plan(&a.plan)?,
            )?)?),
            ReplacementCommand::Apply(a) => {
                let p = read_plan(&a.plan)?;
                let approval = Approval::from_json_slice(
                    &crate::record_io::read(&a.approval, 16_384, signals)?,
                    &p,
                )?;
                Ok(serde_json::to_value(transaction::apply(
                    &p, &approval, signals,
                )?)?)
            }
            ReplacementCommand::Restore(a) => {
                let p = read_plan(&a.plan)?;
                let approval = Approval::from_json_slice(
                    &crate::record_io::read(&a.approval, 16_384, signals)?,
                    &p,
                )?;
                transaction::restore(&p, &approval, signals)?;
                Ok(serde_json::json!({"status":"restored","plan_fingerprint":p.fingerprint}))
            }
        }
    })();
    match outcome {
        Ok(v) => Execution::success(&v),
        Err(e) => Execution::failure(Diagnostic::new(
            DiagnosticCode::ExecutionPlanInvalid,
            DiagnosticSeverity::Error,
            DiagnosticClassification::Input,
            DiagnosticImpact::BlocksCommand,
            e.to_string(),
        )),
    }
}
