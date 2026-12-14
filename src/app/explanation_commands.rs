//! Explicit pinned-record CLI; ordinary scan/plan/optimization does not invoke AI.
use super::Execution;
use crate::outcome::{
    Diagnostic, DiagnosticClassification, DiagnosticCode, DiagnosticImpact, DiagnosticSeverity,
};
use crate::{
    cli::{ExplainCommand, ExplanationInputs},
    explanation::{self, Candidate, Packet, Sidecar, SourceRecord},
    extensions::Digest,
    signals::SignalState,
};
use anyhow::{Result, ensure};
struct Records {
    report: Vec<u8>,
    report_digest: Digest,
    plan: Option<Vec<u8>>,
    plan_digest: Option<Digest>,
}
fn read(inputs: &ExplanationInputs, signals: &SignalState) -> Result<Records> {
    ensure!(
        inputs.plan.is_some() == inputs.plan_blake3.is_some(),
        "plan locator and independent pin must be supplied together"
    );
    let report = crate::record_io::read(&inputs.report, 4_194_304, signals)?;
    let report_digest = Digest {
        algorithm: "blake3-256".into(),
        value: inputs.report_blake3.clone(),
    };
    ensure!(
        Digest::blake3(&report) == report_digest,
        "report bytes differ from supplied pin"
    );
    let plan = inputs
        .plan
        .as_ref()
        .map(|p| crate::record_io::read(p, 4_194_304, signals))
        .transpose()?;
    let plan_digest = inputs.plan_blake3.as_ref().map(|p| Digest {
        algorithm: "blake3-256".into(),
        value: p.clone(),
    });
    if let (Some(bytes), Some(pin)) = (&plan, &plan_digest) {
        ensure!(
            Digest::blake3(bytes) == *pin,
            "plan bytes differ from supplied pin"
        );
    }
    Ok(Records {
        report,
        report_digest,
        plan,
        plan_digest,
    })
}
impl Records {
    fn packet(&self, signals: &SignalState) -> Result<Packet> {
        explanation::prepare(
            true,
            SourceRecord {
                bytes: &self.report,
                digest: &self.report_digest,
            },
            self.plan
                .as_ref()
                .zip(self.plan_digest.as_ref())
                .map(|(bytes, digest)| SourceRecord { bytes, digest }),
            &|| signals.is_cancelled(),
        )?
        .ok_or_else(|| anyhow::anyhow!("explanation preparation unavailable"))
    }
    fn validate(
        &self,
        packet: &Packet,
        candidate: &Candidate,
        signals: &SignalState,
    ) -> Result<Sidecar> {
        explanation::validate_current(
            SourceRecord {
                bytes: &self.report,
                digest: &self.report_digest,
            },
            self.plan
                .as_ref()
                .zip(self.plan_digest.as_ref())
                .map(|(bytes, digest)| SourceRecord { bytes, digest }),
            packet,
            candidate,
            &|| signals.is_cancelled(),
        )
    }
}

fn separate_optimization_output(directory: &std::path::Path, output: &std::path::Path) -> Result<()> {
    ensure!(directory.is_absolute() && directory.canonicalize()?.as_path() == directory,
        "canonical selected optimization run required");
    let parent = output.parent().ok_or_else(||anyhow::anyhow!("advisory parent absent"))?;
    ensure!(output.is_absolute() && parent.canonicalize()?.as_path() == parent,
        "canonical explicit advisory output required");
    ensure!(!output.starts_with(directory) && !directory.starts_with(output),
        "advisory output must be disjoint from retained optimization run");
    crate::record_io::preflight_new(output)
}

fn optimization_packet(inputs: &crate::cli::OptimizationExplanationInputs, signals: &SignalState) -> Result<Packet> {
    let pin = |value: &str| crate::domain::EvidenceDigest {
        algorithm:"blake3-256".into(), value:value.into(),
    };
    explanation::optimization::prepare_mp4_folder(
        true, &inputs.directory, &pin(&inputs.request_blake3), &pin(&inputs.inventory_blake3),
        &|| signals.is_cancelled(),
    )?.ok_or_else(||anyhow::anyhow!("optimization explanation unavailable"))
}
fn optimization_sidecar(
    inputs: &crate::cli::OptimizationExplanationInputs, packet: &Packet,
    candidate: &Candidate, signals: &SignalState,
) -> Result<Sidecar> {
    let pin = |value: &str| crate::domain::EvidenceDigest {
        algorithm:"blake3-256".into(), value:value.into(),
    };
    explanation::optimization::validate_current(
        &inputs.directory, &pin(&inputs.request_blake3), &pin(&inputs.inventory_blake3),
        packet, candidate, &|| signals.is_cancelled(),
    )
}

fn artifact_packet(inputs:&crate::cli::ArtifactExplanationInputs,signals:&SignalState)->Result<Packet>{
    explanation::artifact::prepare(true,explanation::artifact::Kind::parse(&inputs.kind)?,
        &inputs.directory,&Digest{algorithm:"blake3-256".into(),value:inputs.marker_blake3.clone()},
        &Digest{algorithm:"blake3-256".into(),value:inputs.evidence_blake3.clone()},
        &||signals.is_cancelled())?.ok_or_else(||anyhow::anyhow!("candidate explanation unavailable"))
}
fn artifact_sidecar(inputs:&crate::cli::ArtifactExplanationInputs,packet:&Packet,
    candidate:&Candidate,signals:&SignalState)->Result<Sidecar>{
    explanation::artifact::validate_current(explanation::artifact::Kind::parse(&inputs.kind)?,
        &inputs.directory,&Digest{algorithm:"blake3-256".into(),value:inputs.marker_blake3.clone()},
        &Digest{algorithm:"blake3-256".into(),value:inputs.evidence_blake3.clone()},
        packet,candidate,&||signals.is_cancelled())
}

pub(super) fn run(command: ExplainCommand, selection: &crate::configuration::explanation::State,
    signals: &SignalState) -> Execution {
    let result = (|| -> Result<serde_json::Value> {
        match command {
            ExplainCommand::SetupArtifactLocal(a) => {
                let resolution=crate::configuration::explanation::resolve_setup(
                    &crate::record_io::read(&a.request,32_768,signals)?,selection,
                    &crate::configuration::explanation::GenerationLimits{
                        context_tokens:a.context_tokens,output_tokens:a.output_tokens})?;
                Ok(serde_json::to_value(explanation::ollama::setup::write_for_packet(
                    &resolution.request,&a.output_directory,explanation::artifact::PACKET_SCHEMA,signals)?)?)
            }
            ExplainCommand::PrepareArtifact(a) => {
                separate_optimization_output(&a.inputs.directory,&a.output)?;
                let packet=artifact_packet(&a.inputs,signals)?;
                ensure!(artifact_packet(&a.inputs,signals)?==packet,
                    "retained candidate changed before packet publication");
                crate::record_io::write_new(&a.output,&packet,65_536)?;
                Ok(serde_json::to_value(packet)?)
            }
            ExplainCommand::AcceptArtifact(a) => {
                separate_optimization_output(&a.inputs.directory,&a.output)?;
                let packet=Packet::from_json_slice(&crate::record_io::read(&a.packet,65_536,signals)?)?;
                let candidate=Candidate::from_json_slice(&crate::record_io::read(&a.candidate,65_536,signals)?)?;
                let sidecar=artifact_sidecar(&a.inputs,&packet,&candidate,signals)?;
                ensure!(artifact_sidecar(&a.inputs,&packet,&candidate,signals)?==sidecar,
                    "retained candidate changed before advisory publication");
                crate::record_io::write_new(&a.output,&sidecar,131_072)?;
                Ok(serde_json::to_value(sidecar)?)
            }
            ExplainCommand::InspectArtifact(a) => {
                let packet=Packet::from_json_slice(&crate::record_io::read(&a.packet,65_536,signals)?)?;
                let candidate=Candidate::from_json_slice(&crate::record_io::read(&a.candidate,65_536,signals)?)?;
                let bytes=crate::record_io::read(&a.sidecar,131_072,signals)?;
                let raw:serde_json::Value=serde_json::from_slice(&bytes)?;
                crate::contracts::validate(crate::contracts::Contract::ExplanationSidecarV3,&raw)?;
                let sidecar:Sidecar=serde_json::from_slice(&bytes)?;
                ensure!(artifact_sidecar(&a.inputs,&packet,&candidate,signals)?==sidecar,
                    "advisory differs from current pinned candidate records");
                Ok(serde_json::to_value(sidecar)?)
            }
            ExplainCommand::SetupOptimizationLocal(a) => {
                let resolution = crate::configuration::explanation::resolve_setup(
                    &crate::record_io::read(&a.request,32_768,signals)?,
                    selection,
                    &crate::configuration::explanation::GenerationLimits {
                        context_tokens:a.context_tokens, output_tokens:a.output_tokens,
                    },
                )?;
                Ok(serde_json::to_value(explanation::ollama::setup::write_for_packet(
                    &resolution.request,&a.output_directory,explanation::optimization::PACKET_SCHEMA,signals,
                )?)?)
            }
            ExplainCommand::PrepareOptimization(a) => {
                separate_optimization_output(&a.inputs.directory,&a.output)?;
                let packet = optimization_packet(&a.inputs,signals)?;
                ensure!(optimization_packet(&a.inputs,signals)? == packet,
                    "retained optimization evidence changed before packet publication");
                crate::record_io::write_new(&a.output,&packet,65_536)?;
                Ok(serde_json::to_value(packet)?)
            }
            ExplainCommand::AcceptOptimization(a) => {
                separate_optimization_output(&a.inputs.directory,&a.output)?;
                let packet = Packet::from_json_slice(&crate::record_io::read(&a.packet,65_536,signals)?)?;
                let candidate = Candidate::from_json_slice(&crate::record_io::read(&a.candidate,65_536,signals)?)?;
                let sidecar = optimization_sidecar(&a.inputs,&packet,&candidate,signals)?;
                ensure!(optimization_sidecar(&a.inputs,&packet,&candidate,signals)? == sidecar,
                    "retained optimization evidence changed before advisory publication");
                crate::record_io::write_new(&a.output,&sidecar,131_072)?;
                Ok(serde_json::to_value(sidecar)?)
            }
            ExplainCommand::InspectOptimization(a) => {
                let packet = Packet::from_json_slice(&crate::record_io::read(&a.packet,65_536,signals)?)?;
                let candidate = Candidate::from_json_slice(&crate::record_io::read(&a.candidate,65_536,signals)?)?;
                let bytes = crate::record_io::read(&a.sidecar,131_072,signals)?;
                let raw:serde_json::Value = serde_json::from_slice(&bytes)?;
                crate::contracts::validate(crate::contracts::Contract::ExplanationSidecarV2,&raw)?;
                let sidecar:Sidecar = serde_json::from_slice(&bytes)?;
                ensure!(optimization_sidecar(&a.inputs,&packet,&candidate,signals)? == sidecar,
                    "advisory differs from current retained optimization evidence");
                Ok(serde_json::to_value(sidecar)?)
            }
            ExplainCommand::SetupLocal(a) => {
                let resolution = crate::configuration::explanation::resolve_setup(
                    &crate::record_io::read(&a.request, 32_768, signals)?,
                    selection,
                    &crate::configuration::explanation::GenerationLimits {
                        context_tokens: a.context_tokens, output_tokens: a.output_tokens,
                    },
                )?;
                let request = resolution.request;
                Ok(serde_json::to_value(explanation::ollama::setup::write(
                    &request,
                    &a.output_directory,
                    signals,
                )?)?)
            }
            ExplainCommand::SetupStatus(a) => Ok(serde_json::to_value(
                explanation::ollama::setup::inspect(&a.directory, signals)?,
            )?),
            ExplainCommand::Invoke(a) => {
                // Configuration was parsed by the existing resolver. This veto
                // precedes subject/output reads, preflight and provider setup.
                if !selection.enabled {
                    return Ok(serde_json::json!({"status":"disabled",
                        "process_invocation_observed":false,"model_execution_qualified":false,
                        "selection":selection}));
                }
                ensure!(
                    a.output != a.sdk_result_output,
                    "candidate and SDK result require distinct output records"
                );
                crate::record_io::preflight_new(&a.output)?;
                crate::record_io::preflight_new(&a.sdk_result_output)?;
                let profile = explanation::runtime::Profile::from_json_slice(
                    &crate::record_io::read(&a.profile, 16_384, signals)?,
                )?;
                let packet =
                    Packet::from_json_slice(&crate::record_io::read(&a.packet, 65_536, signals)?)?;
                let catalog = crate::extensions::ExtensionCatalog::load(&[a.manifest], &[a.lock])?;
                ensure!(
                    catalog.extensions().len() == 1,
                    "exactly one explicitly selected extension required"
                );
                let output = explanation::runtime::invoke(
                    catalog.extensions()[0].clone(),
                    &profile,
                    &packet,
                    &|| signals.is_cancelled(),
                )?;
                let Some(output) = output else {
                    return Ok(
                        serde_json::json!({"status":"disabled","process_invocation_observed":false,"model_execution_qualified":false}),
                    );
                };
                crate::record_io::write_new(&a.sdk_result_output, &output.sdk_result, 131_072)?;
                crate::record_io::write_new(&a.output, &output.candidate, 65_536)?;
                Ok(
                    serde_json::json!({"status":"candidate_recorded","candidate_fingerprint":crate::extensions::fingerprint(&output.candidate)?,"process_invocation_observed":true,"model_execution_qualified":false,"offline_enforcement_attested":false,"apply_authority":false}),
                )
            }
            ExplainCommand::Prepare(a) => {
                let records = read(&a.inputs, signals)?;
                let p = records.packet(signals)?;
                ensure!(
                    read(&a.inputs, signals)?.packet(signals)? == p,
                    "pinned records changed before packet publication"
                );
                crate::record_io::write_new(&a.output, &p, 65_536)?;
                Ok(serde_json::to_value(p)?)
            }
            ExplainCommand::Accept(a) => {
                let packet =
                    Packet::from_json_slice(&crate::record_io::read(&a.packet, 65_536, signals)?)?;
                let candidate = Candidate::from_json_slice(&crate::record_io::read(
                    &a.candidate,
                    65_536,
                    signals,
                )?)?;
                let sidecar = read(&a.inputs, signals)?.validate(&packet, &candidate, signals)?;
                ensure!(
                    read(&a.inputs, signals)?.validate(&packet, &candidate, signals)? == sidecar,
                    "pinned records changed before advisory publication"
                );
                crate::record_io::write_new(&a.output, &sidecar, 131_072)?;
                Ok(serde_json::to_value(sidecar)?)
            }
            ExplainCommand::Inspect(a) => {
                let packet =
                    Packet::from_json_slice(&crate::record_io::read(&a.packet, 65_536, signals)?)?;
                let candidate = Candidate::from_json_slice(&crate::record_io::read(
                    &a.candidate,
                    65_536,
                    signals,
                )?)?;
                let bytes = crate::record_io::read(&a.sidecar, 131_072, signals)?;
                let raw: serde_json::Value = serde_json::from_slice(&bytes)?;
                crate::contracts::validate(crate::contracts::Contract::ExplanationSidecar, &raw)?;
                let sidecar: Sidecar = serde_json::from_slice(&bytes)?;
                ensure!(
                    read(&a.inputs, signals)?.validate(&packet, &candidate, signals)? == sidecar,
                    "advisory no longer matches pinned records/packet/candidate"
                );
                Ok(serde_json::to_value(sidecar)?)
            }
        }
    })();
    match result {
        Ok(v) => Execution::success(&v),
        Err(_) if signals.is_cancelled() => super::interruption_execution(signals.current(), None),
        Err(e) if e.downcast_ref::<explanation::ollama::availability::Failure>().is_some() => {
            local_failure(*e.downcast_ref::<explanation::ollama::availability::Failure>().unwrap())
        }
        Err(e) => Execution::failure(Diagnostic::new(
            DiagnosticCode::ExecutionPlanInvalid,
            DiagnosticSeverity::Error,
            DiagnosticClassification::Input,
            DiagnosticImpact::BlocksCommand,
            e.to_string(),
        )),
    }
}

fn local_failure(reason: explanation::ollama::availability::Failure) -> Execution {
    use explanation::ollama::availability::Failure;
    let (code, classification) = if reason == Failure::Cancelled {
        (DiagnosticCode::OperationInterrupted, DiagnosticClassification::Interruption)
    } else {
        (DiagnosticCode::RequiredCapabilityUnavailable, DiagnosticClassification::Capability)
    };
    let mut diagnostic = Diagnostic::new(code, DiagnosticSeverity::Error, classification,
        DiagnosticImpact::BlocksCommand, reason.to_string());
    diagnostic.retryable = Some(false);
    Execution::failure(diagnostic)
}

#[cfg(test)]
mod local_failure_tests {
    use super::*;
    use crate::outcome::CommandResult;
    #[test]
    fn local_dispositions_preserve_command_envelope_without_candidate_or_artifacts() {
        use explanation::ollama::availability::Failure;
        for reason in [Failure::ServiceUnavailable, Failure::ModelMissing,
            Failure::RuntimeChanged, Failure::ModelChanged, Failure::ProtocolInvalid,
            Failure::ResponseInvalid, Failure::DeadlineExceeded, Failure::Cancelled] {
            let execution = local_failure(reason);
            let result = CommandResult::resolve("explain invoke", execution.coverage,
                execution.artifacts, execution.diagnostics, execution.result);
            result.validate().unwrap();
            assert_eq!(result.outcome.exit_code.get(),
                if reason == Failure::Cancelled { 130 } else { 4 });
            assert!(result.result.is_none() && result.artifacts.is_empty());
            assert_eq!(result.diagnostics.len(), 1);
            assert!(result.diagnostics[0].message.starts_with(reason.code()));
            assert_eq!(result.diagnostics[0].retryable, Some(false));
        }
    }
}
