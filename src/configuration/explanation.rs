//! One optional-invocation gate inside the existing configuration owner.
//! It never selects a provider/model or overrides an SDK authorization lock.
use super::{PolicyProvenance, PolicySourceKind, SettingExplanation, ShadowedValue};
use serde::{Deserialize, Serialize};

mod setup;
pub use setup::{CONTEXT_ENVIRONMENT, CONTEXT_SETTING, OUTPUT_ENVIRONMENT, OUTPUT_SETTING,
    GenerationLimits, GenerationState, LimitState, SetupResolution, resolve_setup};

pub const SETTING: &str = "explanation.enabled";
pub const ENVIRONMENT: &str = "OPTIFLOW_EXPLANATION_ENABLED";
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
}
impl Settings {
    pub(crate) fn generation_limits(&self) -> GenerationLimits {
        GenerationLimits { context_tokens: self.context_tokens, output_tokens: self.output_tokens }
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct State {
    pub enabled: bool,
    pub provenance: PolicyProvenance,
    pub shadowed_values: Vec<ShadowedValue>,
    #[serde(skip_serializing_if = "GenerationState::is_empty")]
    pub setup_limits: GenerationState,
}
impl Default for State {
    fn default() -> Self {
        Self {
            // Existing explain invoke is explicit opt-in. This preserves it;
            // ordinary deterministic commands still never invoke AI.
            enabled: true,
            provenance: PolicyProvenance {
                source: PolicySourceKind::CompiledDefault,
                detail: "permission for an explicitly selected explanation invocation".into(),
                path: None,
            },
            shadowed_values: Vec::new(),
            setup_limits: GenerationState::default(),
        }
    }
}
impl State {
    pub fn is_default(&self) -> bool {
        self.enabled && self.provenance.source == PolicySourceKind::CompiledDefault
            && self.shadowed_values.is_empty() && self.setup_limits.is_empty()
    }
    pub(crate) fn apply(&mut self, enabled: bool, source: PolicySourceKind) {
        self.shadowed_values.push(ShadowedValue {
            setting: SETTING.into(), value: serde_json::json!(self.enabled),
            provenance: self.provenance.clone(),
        });
        self.enabled = enabled;
        self.provenance = PolicyProvenance {
            source,
            detail: match source {
                PolicySourceKind::Environment => ENVIRONMENT,
                PolicySourceKind::CommandLine => "explain invoke --enabled",
                _ => SETTING,
            }.into(),
            // AI-specific effective diagnostics never carry file paths.
            // The resolver's existing general source records are separate.
            path: None,
        };
    }
    pub(crate) fn explain(&self) -> SettingExplanation {
        SettingExplanation {
            setting: SETTING.into(), value: serde_json::json!(self.enabled),
            provenance: self.provenance.clone(), shadowed_values: self.shadowed_values.clone(),
            category: "optional_explanation".into(), affects_evidence: false, locked: false,
            constraints: "false vetoes explicit invocation; true still requires the selected SDK configuration and lock".into(),
            environment_variable: Some(ENVIRONMENT.into()),
            cli_argument: Some("explain invoke --enabled".into()),
        }
    }
}
