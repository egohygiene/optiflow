//! Setup-only numeric selection. Existing v1 requests remain complete and exact;
//! no configuration state is read by the invocation/SDK-lock owner.
use super::*;
use anyhow::{Context, Result, ensure};
use crate::{contracts::{self, Contract}, explanation::ollama::{Deployment, setup::Request}};
use std::{net::SocketAddr, path::PathBuf};

pub const CONTEXT_SETTING: &str = "explanation.context_tokens";
pub const OUTPUT_SETTING: &str = "explanation.output_tokens";
pub const CONTEXT_ENVIRONMENT: &str = "OPTIFLOW_EXPLANATION_CONTEXT_TOKENS";
pub const OUTPUT_ENVIRONMENT: &str = "OPTIFLOW_EXPLANATION_OUTPUT_TOKENS";
pub const SELECTION_SCHEMA: &str = "optiflow.local-explanation-setup-selection.v1";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationLimits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct LimitState {
    pub value: Option<u64>,
    pub provenance: PolicyProvenance,
    pub shadowed_values: Vec<ShadowedValue>,
}
impl Default for LimitState {
    fn default() -> Self {
        Self {
            value: None,
            provenance: PolicyProvenance {
                source: PolicySourceKind::CompiledDefault,
                detail: "no generation default; an explicit setup limit is required".into(),
                path: None,
            },
            shadowed_values: Vec::new(),
        }
    }
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct GenerationState {
    pub context_tokens: LimitState,
    pub output_tokens: LimitState,
}
impl GenerationState {
    pub fn is_empty(&self) -> bool {
        self.context_tokens.value.is_none() && self.output_tokens.value.is_none()
    }
    pub(crate) fn apply(&mut self, limits: &GenerationLimits, source: PolicySourceKind,
        detail: &str) -> Result<()> {
        for (setting, environment, flag, value, minimum, maximum, target) in [
            (CONTEXT_SETTING, CONTEXT_ENVIRONMENT, "--context-tokens",
                limits.context_tokens, 512, 32_768, &mut self.context_tokens),
            (OUTPUT_SETTING, OUTPUT_ENVIRONMENT, "--output-tokens",
                limits.output_tokens, 1, 2048, &mut self.output_tokens),
        ] {
            let Some(value) = value else { continue; };
            ensure!((minimum..=maximum).contains(&value),
                "explanation setup token limit is outside its supported bound");
            target.shadowed_values.push(ShadowedValue {
                setting: setting.into(), value: serde_json::json!(target.value),
                provenance: target.provenance.clone(),
            });
            target.value = Some(value);
            target.provenance = PolicyProvenance {
                source,
                detail: match source {
                    PolicySourceKind::Environment => environment.into(),
                    PolicySourceKind::CommandLine if detail == "setup_cli" =>
                        format!("explain setup-local {flag}"),
                    PolicySourceKind::CommandLine => "explicit setup request/selection document".into(),
                    _ => setting.into(),
                },
                path: None,
            };
        }
        Ok(())
    }
    pub fn explain(&self, setting: &str) -> Option<SettingExplanation> {
        let (target, environment, flag, constraints) = match setting {
            CONTEXT_SETTING => (&self.context_tokens, CONTEXT_ENVIRONMENT, "--context-tokens",
                "setup only; 512..32768; no default; explicit request values take precedence"),
            OUTPUT_SETTING => (&self.output_tokens, OUTPUT_ENVIRONMENT, "--output-tokens",
                "setup only; 1..2048 and less than resolved context; no default"),
            _ => return None,
        };
        Some(SettingExplanation {
            setting: setting.into(), value: serde_json::json!(target.value),
            provenance: target.provenance.clone(), shadowed_values: target.shadowed_values.clone(),
            category: "optional_explanation_setup".into(), affects_evidence: false, locked: false,
            constraints: constraints.into(), environment_variable: Some(environment.into()),
            cli_argument: Some(format!("explain setup-local {flag}")),
        })
    }
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    schema: String,
    enabled: bool,
    executable: PathBuf,
    working_directory: PathBuf,
    deployment: DeploymentSelection,
    template: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeploymentSelection {
    endpoint: SocketAddr,
    runtime_version: String,
    model_name: String,
    model_sha256: String,
    service_egress_disabled_declared: bool,
    #[serde(default)]
    context_tokens: Option<u64>,
    #[serde(default)]
    output_tokens: Option<u64>,
}
/// The request alone enters the unchanged immutable setup bundle. These two
/// path-free observations explain selection; they grant no invocation authority.
enum SetupInput {
    Complete(Request),
    Selection(Selection),
}
#[derive(Debug)]
pub struct SetupResolution {
    pub request: Request,
    pub context_tokens: SettingExplanation,
    pub output_tokens: SettingExplanation,
}
pub fn resolve_setup(bytes: &[u8], configured: &State, overrides: &GenerationLimits)
    -> Result<SetupResolution>
{
    ensure!(bytes.len() <= 32_768, "local setup selection exceeds 32 KiB");
    let raw: serde_json::Value = serde_json::from_slice(bytes)
        .context("local setup requires a JSON object with an explicit schema")?;
    let (input, explicit) = match raw.get("schema").and_then(serde_json::Value::as_str) {
        Some("optiflow.local-explanation-setup-request.v1") => {
            let request = Request::from_json_slice(bytes)?;
            let limits = GenerationLimits {
                context_tokens: Some(request.deployment.context_tokens),
                output_tokens: Some(request.deployment.output_tokens),
            };
            (SetupInput::Complete(request), limits)
        }
        Some(SELECTION_SCHEMA) => {
            contracts::validate(Contract::ExplanationLocalSetupSelection, &raw)
                .map_err(|_| anyhow::anyhow!("local setup selection does not match its closed contract"))?;
            let selected: Selection = serde_json::from_value(raw)
                .map_err(|_| anyhow::anyhow!("local setup selection has an unsupported typed value"))?;
            ensure!(selected.schema == SELECTION_SCHEMA, "local setup selection schema differs");
            let limits = GenerationLimits {
                context_tokens: selected.deployment.context_tokens,
                output_tokens: selected.deployment.output_tokens,
            };
            (SetupInput::Selection(selected), limits)
        }
        _ => anyhow::bail!("explicit supported local setup request or selection schema required"),
    };
    let mut limits = configured.setup_limits.clone();
    limits.apply(&explicit, PolicySourceKind::CommandLine, "setup_document")?;
    limits.apply(overrides, PolicySourceKind::CommandLine, "setup_cli")?;
    let context_tokens = limits.context_tokens.value
        .context("an explicit resolved context_tokens setup limit is required")?;
    let output_tokens = limits.output_tokens.value
        .context("an explicit resolved output_tokens setup limit is required")?;
    ensure!(output_tokens < context_tokens,
        "resolved output_tokens must be less than context_tokens");
    let request = match input {
        SetupInput::Complete(mut request) => {
            request.deployment.context_tokens = context_tokens;
            request.deployment.output_tokens = output_tokens;
            request
        }
        SetupInput::Selection(selected) => {
            let d = selected.deployment;
            Request {
                schema: "optiflow.local-explanation-setup-request.v1".into(),
                enabled: selected.enabled, executable: selected.executable,
                working_directory: selected.working_directory, template: selected.template,
                deployment: Deployment {
                    endpoint: d.endpoint, runtime_version: d.runtime_version,
                    model_name: d.model_name, model_sha256: d.model_sha256,
                    service_egress_disabled_declared: d.service_egress_disabled_declared,
                    context_tokens, output_tokens,
                },
            }
        }
    };
    contracts::validate(Contract::ExplanationLocalSetupRequest, &request)
        .map_err(|_| anyhow::anyhow!("resolved setup request does not match its complete v1 contract"))?;
    // Round-trip through the existing admission and preserve its canonical
    // typed request order/bytes. No source, model, service or output is observed.
    let request = Request::from_json_slice(&serde_json::to_vec(&request)?)?;
    Ok(SetupResolution {
        request,
        context_tokens: limits.explain(CONTEXT_SETTING).expect("registered context setting"),
        output_tokens: limits.explain(OUTPUT_SETTING).expect("registered output setting"),
    })
}


#[cfg(test)]
mod tests;
