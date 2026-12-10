//! Thin selected-document delivery; no configuration discovery or native work.
use super::{Execution, internal_failure_with_code, interruption_execution};
use crate::cli::MediaCommand;
use crate::outcome::DiagnosticCode;
use crate::signals::SignalState;

pub(super) fn run(command: &MediaCommand, signals: &SignalState) -> Execution {
    let result = (|| -> anyhow::Result<serde_json::Value> {
        match command {
            MediaCommand::GeometryPlan { request } => {
                let raw=crate::record_io::read(request,16_384,signals)?;
                let selected=crate::media_geometry::Request::from_json_slice(&raw)?;
                let plan=crate::media_geometry::resolve(&selected)?;
                anyhow::ensure!(!signals.is_cancelled(),"media geometry planning cancelled");
                Ok(serde_json::to_value(plan)?)
            }
            MediaCommand::BackendPlan { request } => {
                let raw=crate::record_io::read(request,32_768,signals)?;
                let selected=crate::media_backend::Request::from_json_slice(&raw)?;
                let plan=crate::media_backend::resolve(&selected)?;
                anyhow::ensure!(!signals.is_cancelled(),"media backend planning cancelled");
                Ok(serde_json::to_value(plan)?)
            }
        }
    })();
    match result {
        Ok(value)=>Execution::success(&value),
        Err(_) if signals.is_cancelled()=>interruption_execution(signals.current(),None),
        Err(error)=>internal_failure_with_code(DiagnosticCode::InvalidCommandInput,
            "selected media request refused",&error),
    }
}
