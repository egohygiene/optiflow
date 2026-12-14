//! Thin selected-document delivery; native work stays in the owning media APIs.
use super::{Execution, internal_failure_with_code, interruption_execution};
use crate::cli::MediaCommand;
use crate::outcome::DiagnosticCode;
use crate::signals::SignalState;

pub(super) fn run(command: &MediaCommand, signals: &SignalState) -> Execution {
    let result = (|| -> anyhow::Result<serde_json::Value> {
        match command {
            MediaCommand::PreviewComparePlan{request}|MediaCommand::PreviewCompareRun{request}=>{
                let raw=crate::record_io::read(request,131_072,signals)?;
                let selected=crate::mp4_delivery::preview::comparison::Request::from_json_slice(&raw)?;
                if matches!(command,MediaCommand::PreviewComparePlan{..}){
                    Ok(serde_json::to_value(crate::mp4_delivery::preview::comparison::plan(&selected,||signals.is_cancelled())?)?)
                }else{
                    Ok(serde_json::to_value(crate::mp4_delivery::preview::comparison::run(&selected,||signals.is_cancelled())?)?)
                }
            },
            MediaCommand::PreviewCompareStatus{pin}=>{
                let raw=crate::record_io::read(pin,16_384,signals)?;
                let value:serde_json::Value=serde_json::from_slice(&raw)?;
                crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonPin,&value)?;
                let selected:crate::mp4_delivery::preview::comparison::Pin=serde_json::from_slice(&raw)?;
                Ok(serde_json::to_value(crate::mp4_delivery::preview::comparison::inspect_with_cancel(
                    &selected,||signals.is_cancelled())?)?)
            },
            MediaCommand::PreviewPlan { request } | MediaCommand::PreviewRun { request } => {
                let raw=crate::record_io::read(request,131_072,signals)?;
                let selected=crate::mp4_delivery::preview::PreviewRequest::from_json_slice(&raw)?;
                if matches!(command,MediaCommand::PreviewPlan{..}) {
                    Ok(serde_json::to_value(crate::mp4_delivery::preview::plan(&selected,||signals.is_cancelled())?)?)
                } else {
                    Ok(serde_json::to_value(crate::mp4_delivery::preview::run(&selected,||signals.is_cancelled())?)?)
                }
            }
            MediaCommand::PreviewStatus { pin } => {
                let raw=crate::record_io::read(pin,16_384,signals)?;
                let value:serde_json::Value=serde_json::from_slice(&raw)?;
                crate::contracts::validate(crate::contracts::Contract::MediaPreviewPin,&value)?;
                let selected:crate::mp4_delivery::preview::Pin=serde_json::from_slice(&raw)?;
                anyhow::ensure!(!signals.is_cancelled(),"preview inspection cancelled");
                Ok(serde_json::to_value(crate::mp4_delivery::preview::inspect(&selected)?)?)
            }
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
