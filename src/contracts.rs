use anyhow::{Context, Result, bail};
use jsonschema::Registry;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy)]
pub enum Contract {
    MediaPreviewComparisonRequest,
    MediaPreviewComparisonPlan,
    MediaPreviewComparisonEvidence,
    MediaPreviewComparisonReceipt,
    MediaPreviewComparisonPin,
    MediaPreviewComparisonInspection,
    MediaPreviewEvidence,
    MediaPreviewReceipt,
    MediaPreviewInspection,
    MediaPreviewRequest,
    MediaPreviewPlan,
    MediaPreviewPin,
    MediaGeometryRequest,
    MediaGeometryPlan,
    MediaBackendRequest,
    MediaBackendPlan,
    SvgCandidateRequest,
    SvgCandidatePlan,
    SvgCandidateEvidence,
    SvgCandidateArtifactSet,
    ExplanationLocalSetupRequest,
    ExplanationLocalSetupSelection,
    ExplanationLocalSetupReport,
    ExplanationLocalSetupReportV2,
    ExplanationLocalSetupReportV3,
    ExplanationOllamaConfig,
    ExplanationLocalNotes,
    VideoReplacementValidationRecord,
    VideoReplacementPlan,
    VideoReplacementApproval,
    ReplacementEventV2,

    VideoReplacementValidation,
    ExplanationRuntimeProfile,
    ExplanationRuntimeConfig,
    StagedVideoReplacement,
    VideoFolderProtocolV2,
    PngFolderProtocol,
    ReplacementEvent,
    ReplacementPlan,
    PngFinalizationPreview,
    PngFinalizationAuthorization,
    ReplacementApproval,
    StrongPropertyCopyReceipt,
    DescriptorPropertyObservation,
    VideoCandidateRequestV2,
    VideoProductionRequestV2,
    VideoCandidateEvidenceV2,
    VideoCandidateArtifactSetV2,
    ExplanationPacket,
    ExplanationPacketV2,
    ExplanationPacketV3,
    ExplanationCandidate,
    ExplanationSidecar,
    ExplanationSidecarV2,
    ExplanationSidecarV3,
    Execution,
    ExecutionMutation,
    ExecutionRecoveryEvent,
    ExecutionRecoveryReport,
    ExecutionFinalizationPreview,
    ExecutionFinalizationAuthorization,
    ExecutionFinalizationEvent,
    ExecutionFinalizationStatus,
    ExecutionMacosCopyProperties,
    ArtifactSet,
    Run,
    Report,
    Plan,
    CommandResult,
    Config,
    EffectivePolicy,
    MediaProfileEvidence,
    PngCandidateContract,
    PngCandidateEvidence,
    VideoCandidateRequest,
    VideoCandidateEvidence,
    VideoProductionRequest,
    VideoFolderProtocol,
    VideoCandidateArtifactSet,
    ExtensionManifest,
    ExtensionLock,
    ExtensionInvocation,
    ExtensionResult,
}

pub fn validate<T: Serialize>(contract: Contract, value: &T) -> Result<()> {
    let instance = serde_json::to_value(value).context("failed to serialize contract value")?;
    let schema_document = schema(contract)?;
    let validator = match contract {
        Contract::SvgCandidateRequest
        | Contract::SvgCandidatePlan
        | Contract::SvgCandidateEvidence
        | Contract::SvgCandidateArtifactSet
        | Contract::Execution
        | Contract::ExecutionMutation
        | Contract::ExecutionRecoveryEvent
        | Contract::ExecutionRecoveryReport
        | Contract::PngFinalizationPreview
        | Contract::PngFinalizationAuthorization
        | Contract::ExecutionFinalizationPreview
        | Contract::ExecutionFinalizationAuthorization
        | Contract::ExecutionFinalizationEvent
        | Contract::ExecutionFinalizationStatus
        | Contract::PngCandidateEvidence
        | Contract::VideoCandidateEvidence
        | Contract::VideoCandidateArtifactSet
        | Contract::VideoCandidateEvidenceV2
        | Contract::VideoCandidateArtifactSetV2 => jsonschema::options()
            .should_validate_formats(true)
            .build(&schema_document)
            .context("failed to compile strict-format schema")?,
        Contract::Report => {
            let run_schema = schema(Contract::Run)?;
            let media_profile_schema = schema(Contract::MediaProfileEvidence)?;
            let registry = Registry::new()
                .add(
                    "https://github.com/egohygiene/optiflow/schemas/run.schema.json",
                    run_schema,
                )?
                .add(
                    "https://github.com/egohygiene/optiflow/schemas/media-profile-evidence-v1.schema.json",
                    media_profile_schema,
                )?
                .prepare()?;
            jsonschema::options()
                .with_registry(&registry)
                .build(&schema_document)
                .context("failed to compile report schema")?
        }
        _ => {
            jsonschema::validator_for(&schema_document).context("failed to compile JSON Schema")?
        }
    };
    if let Err(error) = validator.validate(&instance) {
        bail!(
            "contract validation failed at {}: {error}",
            error.instance_path()
        );
    }
    Ok(())
}

pub fn schema(contract: Contract) -> Result<Value> {
    let source = match contract {
        Contract::MediaPreviewComparisonRequest
        | Contract::MediaPreviewComparisonPlan
        | Contract::MediaPreviewComparisonEvidence
        | Contract::MediaPreviewComparisonReceipt
        | Contract::MediaPreviewComparisonPin
        | Contract::MediaPreviewComparisonInspection => include_str!("../schemas/media-preview-comparison-v1.schema.json"),
        Contract::MediaPreviewEvidence => include_str!("../schemas/media-preview-evidence-v1.schema.json"),
        Contract::MediaPreviewReceipt => include_str!("../schemas/media-preview-receipt-v1.schema.json"),
        Contract::MediaPreviewInspection => include_str!("../schemas/media-preview-inspection-v1.schema.json"),
        Contract::MediaPreviewRequest => include_str!("../schemas/media-preview-request-v1.schema.json"),
        Contract::MediaPreviewPlan => include_str!("../schemas/media-preview-plan-v1.schema.json"),
        Contract::MediaPreviewPin => include_str!("../schemas/media-preview-pin-v1.schema.json"),
        Contract::MediaGeometryRequest => include_str!("../schemas/media-geometry-request-v1.schema.json"),
        Contract::MediaGeometryPlan => include_str!("../schemas/media-geometry-plan-v1.schema.json"),
        Contract::MediaBackendRequest => include_str!("../schemas/media-backend-request-v1.schema.json"),
        Contract::MediaBackendPlan => include_str!("../schemas/media-backend-plan-v1.schema.json"),
        Contract::SvgCandidateRequest => include_str!("../schemas/svg-candidate-request-v1.schema.json"),
        Contract::SvgCandidatePlan => include_str!("../schemas/svg-candidate-plan-v1.schema.json"),
        Contract::SvgCandidateEvidence => include_str!("../schemas/svg-candidate-evidence-v1.schema.json"),
        Contract::SvgCandidateArtifactSet => include_str!("../schemas/svg-candidate-artifact-set-v1.schema.json"),
        Contract::ExplanationLocalSetupRequest => {
            include_str!("../schemas/local-explanation-setup-request-v1.schema.json")
        }
        Contract::ExplanationLocalSetupSelection => {
            include_str!("../schemas/local-explanation-setup-selection-v1.schema.json")
        }
        Contract::ExplanationLocalSetupReport => {
            include_str!("../schemas/local-explanation-setup-report-v1.schema.json")
        }
        Contract::ExplanationOllamaConfig => {
            include_str!("../schemas/evidence-explanation-runtime-config-v2.schema.json")
        }
        Contract::ExplanationLocalNotes => {
            include_str!("../schemas/explanation-local-notes-v1.schema.json")
        }
        Contract::VideoReplacementValidationRecord => {
            include_str!("../schemas/video-replacement-validation-record-v1.schema.json")
        }
        Contract::VideoReplacementPlan => {
            include_str!("../schemas/video-replacement-plan-v1.schema.json")
        }
        Contract::VideoReplacementApproval => {
            include_str!("../schemas/video-replacement-approval-v1.schema.json")
        }
        Contract::ReplacementEventV2 => include_str!("../schemas/replacement-event-v2.schema.json"),

        Contract::VideoReplacementValidation => {
            include_str!("../schemas/video-replacement-validation-v1.schema.json")
        }
        Contract::ExplanationRuntimeProfile => {
            include_str!("../schemas/evidence-explanation-runtime-profile-v1.schema.json")
        }
        Contract::ExplanationRuntimeConfig => {
            include_str!("../schemas/evidence-explanation-runtime-config-v1.schema.json")
        }
        Contract::StagedVideoReplacement => {
            include_str!("../schemas/staged-video-replacement-review-v1.schema.json")
        }
        Contract::VideoFolderProtocolV2 => include_str!("../schemas/video-folder-v2.schema.json"),
        Contract::PngFolderProtocol => include_str!("../schemas/png-folder-v1.schema.json"),
        Contract::ReplacementEvent => include_str!("../schemas/replacement-event-v1.schema.json"),
        Contract::ReplacementPlan => include_str!("../schemas/replacement-plan-v1.schema.json"),
        Contract::PngFinalizationPreview => include_str!("../schemas/png-finalization-preview-v1.schema.json"),
        Contract::PngFinalizationAuthorization => include_str!("../schemas/png-finalization-authorization-v1.schema.json"),
        Contract::ReplacementApproval => {
            include_str!("../schemas/replacement-approval-v1.schema.json")
        }
        Contract::StrongPropertyCopyReceipt => {
            include_str!("../schemas/strong-property-copy-receipt-v1.schema.json")
        }
        Contract::DescriptorPropertyObservation => {
            include_str!("../schemas/descriptor-property-observation-v1.schema.json")
        }
        Contract::VideoCandidateRequestV2 => {
            include_str!("../schemas/video-candidate-request-v2.schema.json")
        }
        Contract::VideoProductionRequestV2 => {
            include_str!("../schemas/video-production-request-v2.schema.json")
        }
        Contract::VideoCandidateEvidenceV2 => {
            include_str!("../schemas/video-candidate-evidence-v2.schema.json")
        }
        Contract::VideoCandidateArtifactSetV2 => {
            include_str!("../schemas/video-candidate-artifact-set-v2.schema.json")
        }
        Contract::ExplanationPacket => include_str!("../schemas/explanation-packet-v1.schema.json"),
        Contract::ExplanationPacketV2 => include_str!("../schemas/explanation-packet-v2.schema.json"),
        Contract::ExplanationPacketV3 => include_str!("../schemas/explanation-packet-v3.schema.json"),
        Contract::ExplanationSidecarV3 => include_str!("../schemas/explanation-sidecar-v3.schema.json"),
        Contract::ExplanationLocalSetupReportV3 => include_str!("../schemas/local-explanation-setup-report-v3.schema.json"),
        Contract::ExplanationSidecarV2 => include_str!("../schemas/explanation-sidecar-v2.schema.json"),
        Contract::ExplanationLocalSetupReportV2 => include_str!("../schemas/local-explanation-setup-report-v2.schema.json"),
        Contract::ExplanationCandidate => {
            include_str!("../schemas/explanation-candidate-v1.schema.json")
        }
        Contract::ExplanationSidecar => {
            include_str!("../schemas/explanation-sidecar-v1.schema.json")
        }
        Contract::Execution => include_str!("../schemas/execution-v1.schema.json"),
        Contract::ExecutionMutation => include_str!("../schemas/execution-mutation-v2.schema.json"),
        Contract::ExecutionRecoveryEvent => {
            include_str!("../schemas/execution-recovery-event-v3.schema.json")
        }
        Contract::ExecutionRecoveryReport => {
            include_str!("../schemas/execution-recovery-report-v3.schema.json")
        }
        Contract::ExecutionFinalizationPreview => {
            include_str!("../schemas/execution-finalization-preview-v4.schema.json")
        }
        Contract::ExecutionFinalizationAuthorization => {
            include_str!("../schemas/execution-finalization-authorization-v4.schema.json")
        }
        Contract::ExecutionFinalizationEvent => {
            include_str!("../schemas/execution-finalization-event-v4.schema.json")
        }
        Contract::ExecutionFinalizationStatus => {
            include_str!("../schemas/execution-finalization-status-v4.schema.json")
        }
        Contract::ExecutionMacosCopyProperties => {
            include_str!("../schemas/execution-properties-macos-cross-copy-v1.schema.json")
        }
        Contract::ArtifactSet => include_str!("../schemas/artifact-set-v1.schema.json"),
        Contract::Run => include_str!("../schemas/run.schema.json"),
        Contract::Report => include_str!("../schemas/report.schema.json"),
        Contract::Plan => include_str!("../schemas/plan.schema.json"),
        Contract::CommandResult => include_str!("../schemas/command-result.schema.json"),
        Contract::Config => include_str!("../schemas/config-v1.schema.json"),
        Contract::EffectivePolicy => include_str!("../schemas/effective-policy-v1.schema.json"),
        Contract::MediaProfileEvidence => {
            include_str!("../schemas/media-profile-evidence-v1.schema.json")
        }
        Contract::PngCandidateContract => {
            include_str!("../schemas/png-candidate-contract-v1.schema.json")
        }
        Contract::PngCandidateEvidence => {
            include_str!("../schemas/png-candidate-evidence-v1.schema.json")
        }
        Contract::VideoProductionRequest => {
            include_str!("../schemas/video-production-request-v1.schema.json")
        }
        Contract::VideoFolderProtocol => include_str!("../schemas/video-folder-v1.schema.json"),
        Contract::VideoCandidateEvidence => {
            include_str!("../schemas/video-candidate-evidence-v1.schema.json")
        }
        Contract::VideoCandidateArtifactSet => {
            include_str!("../schemas/video-candidate-artifact-set-v1.schema.json")
        }
        Contract::VideoCandidateRequest => {
            include_str!("../schemas/video-candidate-request-v1.schema.json")
        }
        Contract::ExtensionManifest => include_str!("../schemas/extension-manifest-v1.schema.json"),
        Contract::ExtensionLock => include_str!("../schemas/extension-lock-v1.schema.json"),
        Contract::ExtensionInvocation => {
            include_str!("../schemas/extension-invocation-v1.schema.json")
        }
        Contract::ExtensionResult => include_str!("../schemas/extension-result-v1.schema.json"),
    };
    let mut value:Value=serde_json::from_str(source).context("checked-in JSON Schema is invalid JSON")?;
    let view=match contract{
        Contract::MediaPreviewComparisonRequest=>Some("request"),
        Contract::MediaPreviewComparisonPlan=>Some("plan"),
        Contract::MediaPreviewComparisonEvidence=>Some("evidence"),
        Contract::MediaPreviewComparisonReceipt=>Some("receipt"),
        Contract::MediaPreviewComparisonPin=>Some("pin"),
        Contract::MediaPreviewComparisonInspection=>Some("inspection"),
        _=>None,
    };
    if let Some(view)=view{value["$ref"]=Value::String(format!("#/$defs/{view}"));}
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Map, json};

    fn result(class: &str, exit_code: u64) -> Value {
        json!({
            "schema": "optiflow.command-result.v1",
            "command": "scan",
            "outcome": { "class": class, "exit_code": exit_code },
            "artifacts": [],
            "diagnostics": [],
            "result": null
        })
    }

    #[test]
    fn command_result_schema_accepts_every_stable_outcome_mapping() {
        let mut success = result("success", 0);
        success["coverage"] = json!({ "status": "complete" });
        success["result"] = json!({});

        let mut partial = result("partial_success", 3);
        partial["coverage"] = json!({ "status": "partial" });
        partial["artifacts"] = json!([{
            "kind": "report",
            "schema": "optiflow.report.v3",
            "run_id": "018f47a2-4f17-7b00-8000-000000000000",
            "path": { "encoding": "utf8", "value": "/tmp/report.json" }
        }]);

        for document in [
            success,
            result("internal_failure", 1),
            result("invalid_input", 2),
            partial,
            result("capability_unavailable", 4),
            result("stale_state", 5),
            result("interrupted", 130),
            result("terminated", 143),
        ] {
            validate(Contract::CommandResult, &document).expect("valid command result");
        }
    }

    #[test]
    fn command_result_schema_rejects_contradictory_outcomes() {
        let cases = [
            result("success", 3),
            {
                let mut value = result("success", 0);
                value["coverage"] = json!({ "status": "partial" });
                value
            },
            {
                let mut value = result("partial_success", 3);
                value["coverage"] = json!({ "status": "partial" });
                value
            },
            result("unknown", 0),
        ];

        for document in cases {
            assert!(validate(Contract::CommandResult, &document).is_err());
        }
    }

    #[test]
    fn command_result_schema_closes_diagnostics_and_native_paths() {
        let mut invalid_diagnostic = result("invalid_input", 2);
        invalid_diagnostic["diagnostics"] = json!([{
            "code": "not_a_public_code",
            "severity": "error",
            "classification": "input",
            "impact": "blocks_command",
            "message": "invalid"
        }]);
        assert!(validate(Contract::CommandResult, &invalid_diagnostic).is_err());

        let mut invalid_path = result("partial_success", 3);
        invalid_path["coverage"] = json!({ "status": "partial" });
        invalid_path["artifacts"] = json!([{
            "kind": "report",
            "schema": "optiflow.report.v3",
            "path": { "encoding": "locale_text", "value": "/tmp/report.json" }
        }]);
        assert!(validate(Contract::CommandResult, &invalid_path).is_err());
    }

    #[test]
    fn configuration_schema_accepts_the_typed_surface_and_rejects_extensions() {
        let complete = json!({
            "schema": "optiflow.config.v1",
            "output": { "format": "json" },
            "state": { "directory": "./state" },
            "scan": {
                "follow_symlinks": false,
                "include_hidden": true,
                "cross_filesystems": false,
                "probe_media": true
            }
        });
        validate(Contract::Config, &json!({ "schema": "optiflow.config.v1" }))
            .expect("minimal configuration");
        validate(Contract::Config, &complete).expect("complete configuration");

        for invalid in [
            json!({}),
            json!({ "schema": "optiflow.config.v2" }),
            json!({ "schema": "optiflow.config.v1", "unknown": true }),
            json!({ "schema": "optiflow.config.v1", "scan": { "unknown": true } }),
            json!({ "schema": "optiflow.config.v1", "output": { "format": "yaml" } }),
            json!({ "schema": "optiflow.config.v1", "state": { "directory": "" } }),
        ] {
            assert!(validate(Contract::Config, &invalid).is_err());
        }
    }

    #[test]
    fn effective_policy_schema_requires_every_leaf_provenance_record() {
        let provenance_keys = [
            "presentation_policy.output_format",
            "operational_policy.state_directory",
            "evidence_policy.follow_symlinks",
            "evidence_policy.include_hidden",
            "evidence_policy.cross_filesystems",
            "evidence_policy.probe_media",
            "evidence_policy.exact_grouping_profile",
            "evidence_policy.observation_stability",
            "evidence_policy.unstable_observations",
            "evidence_policy.maximum_observation_attempts",
            "safety_invariants.source_mutation",
            "safety_invariants.apply_enabled",
            "safety_invariants.shell_execution",
            "safety_invariants.artifact_validation_required",
            "safety_invariants.atomic_artifact_commit_required",
            "safety_invariants.current_stability_required_for_exact_groups",
        ];
        let provenance = provenance_keys
            .into_iter()
            .map(|key| {
                (
                    key.to_owned(),
                    json!({ "source": "locked_invariant", "detail": "contract test" }),
                )
            })
            .collect::<Map<String, Value>>();
        let policy = json!({
            "schema": "optiflow.effective-policy.v1",
            "evidence_policy": {
                "follow_symlinks": false,
                "include_hidden": false,
                "cross_filesystems": false,
                "probe_media": true,
                "exact_grouping_profile": "size_and_blake3_256",
                "observation_stability": "required",
                "unstable_observations": "exclude",
                "maximum_observation_attempts": 2
            },
            "operational_policy": {
                "state_directory": { "encoding": "unix_bytes", "base64": "L3RtcC9zdGF0ZQ==" }
            },
            "presentation_policy": { "output_format": "human" },
            "safety_invariants": {
                "source_mutation": false,
                "apply_enabled": false,
                "shell_execution": false,
                "artifact_validation_required": true,
                "atomic_artifact_commit_required": true,
                "current_stability_required_for_exact_groups": true
            },
            "fingerprints": {
                "effective_configuration": { "algorithm": "blake3-256", "value": "0".repeat(64) },
                "evidence_policy": { "algorithm": "blake3-256", "value": "1".repeat(64) }
            },
            "provenance": provenance
        });
        validate(Contract::EffectivePolicy, &policy).expect("complete effective policy");

        let mut missing = policy.clone();
        missing["provenance"]
            .as_object_mut()
            .expect("provenance object")
            .remove("evidence_policy.probe_media");
        assert!(validate(Contract::EffectivePolicy, &missing).is_err());

        let mut extended = policy;
        extended["provenance"]["unrecognized.setting"] =
            json!({ "source": "compiled_default", "detail": "not public" });
        assert!(validate(Contract::EffectivePolicy, &extended).is_err());
    }

    #[test]
    fn media_profile_example_is_valid_and_contradictory_claims_fail_closed() {
        let example: Value =
            serde_json::from_str(include_str!("../examples/media-profile-evidence-v1.json"))
                .expect("media-profile example JSON");
        validate(Contract::MediaProfileEvidence, &example).expect("valid media-profile example");

        let mut estimated = example.clone();
        estimated["entries"][0]["opportunity"]["estimated_output_bytes"] = json!(64);
        assert!(validate(Contract::MediaProfileEvidence, &estimated).is_err());

        let mut provider_absent = example.clone();
        provider_absent["entries"][0]["provider"] = Value::Null;
        assert!(validate(Contract::MediaProfileEvidence, &provider_absent).is_err());

        let mut limited_opportunity = example;
        limited_opportunity["entries"][0]["limitations"] = json!(["provider_evidence_invalid"]);
        assert!(validate(Contract::MediaProfileEvidence, &limited_opportunity).is_err());

        let mut contradictory_partial = limited_opportunity;
        contradictory_partial["entries"][0]["limitations"] = json!([]);
        let opportunity_entry = contradictory_partial["entries"][0].clone();
        contradictory_partial["entries"] = json!([opportunity_entry.clone(), opportunity_entry]);
        contradictory_partial["coverage"] = json!({
            "status": "partial",
            "candidate_media_count": 2,
            "complete_evidence_count": 1,
            "limited_evidence_count": 1,
            "opportunity_count": 1,
            "limitations": ["provider_result_unavailable"]
        });
        assert!(validate(Contract::MediaProfileEvidence, &contradictory_partial).is_err());
    }
}
