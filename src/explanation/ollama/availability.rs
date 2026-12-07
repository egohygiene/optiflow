//! Fixed local-wrapper dispositions; no provider text or deployment locators escape.
use crate::extensions::{ExtensionDiagnostic, ExtensionOutcome, ExtensionResultV1};
use std::{error::Error, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Failure {
    ServiceUnavailable,
    ModelMissing,
    RuntimeChanged,
    ModelChanged,
    ProtocolInvalid,
    ResponseInvalid,
    DeadlineExceeded,
    Cancelled,
}
impl Failure {
    const ALL: [Self; 8] = [
        Self::ServiceUnavailable, Self::ModelMissing, Self::RuntimeChanged,
        Self::ModelChanged, Self::ProtocolInvalid, Self::ResponseInvalid,
        Self::DeadlineExceeded, Self::Cancelled,
    ];
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::ServiceUnavailable => "local_service_unavailable",
            Self::ModelMissing => "local_model_missing",
            Self::RuntimeChanged => "local_runtime_changed",
            Self::ModelChanged => "local_model_changed",
            Self::ProtocolInvalid => "local_protocol_invalid",
            Self::ResponseInvalid => "local_response_invalid",
            Self::DeadlineExceeded => "local_deadline_exceeded",
            Self::Cancelled => "local_cancelled",
        }
    }
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::ServiceUnavailable => "selected local service could not be reached; no retry or fallback",
            Self::ModelMissing => "selected local model is missing; no pull or model substitution",
            Self::RuntimeChanged => "local runtime version differs from the selected pin; candidate refused",
            Self::ModelChanged => "selected local model digest changed; candidate refused",
            Self::ProtocolInvalid => "local service protocol is invalid; candidate refused",
            Self::ResponseInvalid => "local generated response failed validation; candidate refused",
            Self::DeadlineExceeded => "local deadline exhausted; generation status may be unknown; no automatic retry",
            Self::Cancelled => "local invocation cancelled; generation status may be unknown; no automatic retry",
        }
    }
    pub(crate) fn outcome(self) -> ExtensionOutcome {
        match self {
            Self::ServiceUnavailable | Self::ModelMissing => ExtensionOutcome::Unavailable,
            Self::Cancelled => ExtensionOutcome::Cancelled,
            _ => ExtensionOutcome::Failed,
        }
    }
    pub(crate) fn diagnostic(self) -> ExtensionDiagnostic {
        ExtensionDiagnostic {
            code: self.code().into(),
            message: self.message().into(),
            retryable: false,
        }
    }
    /// Called only after the SDK has validated invocation, provenance and effects.
    /// Never trust arbitrary diagnostic text, an unknown code or a changed pairing.
    pub(crate) fn from_result(result: &ExtensionResultV1) -> Option<Self> {
        let [diagnostic] = result.diagnostics.as_slice() else { return None; };
        Self::ALL.into_iter().find(|reason| {
            result.outcome == reason.outcome()
                && diagnostic.code == reason.code()
                && diagnostic.message == reason.message()
                && !diagnostic.retryable
                && result.progress.is_empty()
                && result.coverage.status == crate::extensions::ExtensionCoverageStatus::Partial
                && !result.coverage.limitations.is_empty()
                && result.consumed_artifacts.is_empty()
                && result.evidence.is_empty() && result.policy_contributions.is_empty()
                && result.plan_operations.is_empty() && result.validations.is_empty()
                && result.reports.is_empty() && result.observed_effects.is_empty()
        })
    }
}
impl fmt::Display for Failure {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "{}: {}", self.code(), self.message())
    }
}
impl Error for Failure {}
