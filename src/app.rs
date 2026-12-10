use std::path::Path;

use serde::Serialize;

use crate::adapters::ffprobe;
use crate::cli::{CacheCommand, Cli, Command, ConfigCommand, OutputFormat, PlanCommand};
use crate::configuration::ConfigurationResolution;
use crate::domain::{DoctorReport, NativePath};
use crate::outcome::{
    ArtifactReference, CommandResult, CoverageStatus, Diagnostic, DiagnosticClassification,
    DiagnosticCode, DiagnosticImpact, DiagnosticSeverity,
};
use crate::signals::{Interruption, SignalState};
use crate::state::StateStore;

mod candidate_commands;
mod diagnostics_commands;
mod execution_commands;
mod explanation_commands;
mod extension_commands;
mod mp4_commands;
mod media_commands;
mod optimize_commands;
mod replacement_commands;
mod reporting;
mod scan;
mod svg_commands;
mod video_commands;

pub(super) struct Execution {
    pub(super) coverage: Option<CoverageStatus>,
    pub(super) artifacts: Vec<ArtifactReference>,
    pub(super) diagnostics: Vec<Diagnostic>,
    pub(super) result: Option<serde_json::Value>,
}

impl Execution {
    pub(super) fn success<T: Serialize>(result: &T) -> Self {
        Self {
            coverage: None,
            artifacts: Vec::new(),
            diagnostics: Vec::new(),
            result: serde_json::to_value(result).ok(),
        }
    }

    pub(super) fn failure(diagnostic: Diagnostic) -> Self {
        Self {
            coverage: None,
            artifacts: Vec::new(),
            diagnostics: vec![diagnostic],
            result: None,
        }
    }
}

pub fn run(cli: Cli, signals: &SignalState) -> (CommandResult, OutputFormat) {
    if let Command::Media(a) = &cli.command {
        if cli.config.is_some() {
            return (CommandResult::failure(cli.command_name(), Diagnostic::new(
                DiagnosticCode::ConfigurationSelectorConflict, DiagnosticSeverity::Error,
                DiagnosticClassification::Input, DiagnosticImpact::BlocksCommand,
                "media commands consume an explicit frozen request and cannot select configuration overrides",
            )), cli.selected_output_format());
        }
        let execution=media_commands::run(&a.command,signals);
        return (CommandResult::resolve(cli.command_name(),execution.coverage,execution.artifacts,
            execution.diagnostics,execution.result),cli.selected_output_format());
    }
    if let Command::Diagnostics(a) = &cli.command {
        let value = diagnostics_commands::run(&a.command, signals);
        return (
            CommandResult::resolve(
                cli.command_name(),
                value.coverage,
                value.artifacts,
                value.diagnostics,
                value.result,
            ),
            cli.selected_output_format(),
        );
    }
    if let Command::Mp4Delivery(a) = &cli.command {
        if matches!(&a.command, crate::cli::Mp4DeliveryCommand::RunHandoff(_))
            && cli.config.is_some()
        {
            return (
                CommandResult::failure(
                    cli.command_name(),
                    Diagnostic::new(
                        DiagnosticCode::ConfigurationSelectorConflict,
                        DiagnosticSeverity::Error,
                        DiagnosticClassification::Input,
                        DiagnosticImpact::BlocksCommand,
                        "run-handoff consumes a frozen request and cannot select a configuration override",
                    ),
                ),
                cli.selected_output_format(),
            );
        }
        let configuration = if a.command.uses_configuration() {
            match crate::configuration::resolve(&cli) {
                Ok(value) => Some(value),
                Err(error) => {
                    return (
                        CommandResult::failure(cli.command_name(), *error),
                        cli.selected_output_format(),
                    );
                }
            }
        } else {
            None
        };
        let format = configuration
            .as_ref()
            .map(|v| v.runtime.output_format)
            .unwrap_or_else(|| cli.selected_output_format());
        let execution = mp4_commands::run(&a.command, configuration.as_ref(), signals);
        return (
            CommandResult::resolve(
                cli.command_name(),
                execution.coverage,
                execution.artifacts,
                execution.diagnostics,
                execution.result,
            ),
            format,
        );
    }
    if matches!(&cli.command, Command::ReleaseContract) {
        return (
            CommandResult::resolve(
                "release-contract",
                None,
                Vec::new(),
                Vec::new(),
                Some(crate::release_contract::describe()),
            ),
            cli.selected_output_format(),
        );
    }
    if let Command::VideoFolder(a) = &cli.command {
        if matches!(&a.command, crate::cli::VideoFolderCommand::Profiles) {
            return (
                CommandResult::resolve(
                    "video-folder profiles",
                    None,
                    Vec::new(),
                    Vec::new(),
                    Some(crate::video_folder::profiles()),
                ),
                cli.selected_output_format(),
            );
        }
        if let crate::cli::VideoFolderCommand::Preview(request) = &a.command {
            let execution = video_commands::preview(request, signals);
            return (
                CommandResult::resolve(
                    "video-folder preview",
                    execution.coverage,
                    execution.artifacts,
                    execution.diagnostics,
                    execution.result,
                ),
                cli.selected_output_format(),
            );
        }
    }
    let command_name = cli.command_name();
    let fallback_output_format = cli.selected_output_format();
    let resolution = match crate::configuration::resolve(&cli) {
        Ok(resolution) => resolution,
        Err(diagnostic) => {
            return (
                CommandResult::failure(command_name, *diagnostic),
                fallback_output_format,
            );
        }
    };
    let output_format = resolution.runtime.output_format;
    let state_directory = resolution.runtime.state_directory.clone();
    let scan_options = resolution.runtime.scan.clone();
    let effective_policy = resolution.policy.clone();
    if signals.is_cancelled() {
        let execution = interruption_execution(signals.current(), None);
        return (
            CommandResult::resolve(
                command_name,
                execution.coverage,
                execution.artifacts,
                execution.diagnostics,
                execution.result,
            ),
            output_format,
        );
    }
    let execution = match cli.command {
        Command::Media(a) => media_commands::run(&a.command, signals),
        Command::Diagnostics(a) => diagnostics_commands::run(&a.command, signals),
        Command::ReleaseContract => Execution::success(&crate::release_contract::describe()),
        Command::Mp4Delivery(a) => mp4_commands::run(&a.command, Some(&resolution), signals),
        Command::Doctor => run_doctor(&state_directory),
        Command::Explain(a) => explanation_commands::run(a.command, &resolution.explanation, signals),
        Command::VideoFolder(a) => video_commands::folder(a.command, signals),
        Command::Optimize(arguments) => {
            optimize_commands::run(arguments.command, &effective_policy, signals)
        }
        Command::Replacement(arguments) => replacement_commands::run(
            arguments.command,
            &state_directory,
            &effective_policy,
            signals,
        ),
        Command::Scan(arguments) => scan::run(
            &state_directory,
            &arguments,
            &scan_options,
            &effective_policy,
            signals,
        ),
        Command::Report(arguments) => {
            reporting::run_report(&state_directory, &arguments.run, &effective_policy)
        }
        Command::Plan(arguments) => match arguments.command {
            PlanCommand::Execution(arguments) => {
                execution_commands::plan(&arguments, &state_directory, &effective_policy, signals)
            }
            PlanCommand::Approve(arguments) => execution_commands::approve(&arguments),
            PlanCommand::ExactDuplicates(arguments) => reporting::run_plan(
                &state_directory,
                &arguments.run,
                arguments.output.as_deref(),
                &effective_policy,
            ),
        },
        Command::Apply(arguments) => {
            execution_commands::apply(&arguments, &state_directory, &effective_policy, signals)
        }
        Command::Candidate(arguments) => candidate_commands::run(
            arguments.command,
            &state_directory,
            &effective_policy,
            signals,
        ),
        Command::Execution(arguments) => execution_commands::recovery(
            arguments.command,
            &state_directory,
            &effective_policy,
            signals,
        ),
        Command::Cache(arguments) => match arguments.command {
            CacheCommand::Status => run_cache_status(&state_directory),
        },
        Command::Config(arguments) => run_config(&resolution, arguments.command),
        Command::Extensions(arguments) => extension_commands::run(arguments.command),
    };
    (
        CommandResult::resolve(
            command_name,
            execution.coverage,
            execution.artifacts,
            execution.diagnostics,
            execution.result,
        ),
        output_format,
    )
}

fn run_doctor(state_directory: &Path) -> Execution {
    let state_ready = StateStore::open(state_directory).is_ok();
    let report = DoctorReport {
        optiflow_version: env!("CARGO_PKG_VERSION").to_owned(),
        platform: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
        state_directory: state_directory.to_string_lossy().into_owned(),
        state_ready,
        tools: vec![
            ffprobe::status("ffprobe", "optional media stream inventory"),
            ffprobe::status("ffmpeg", "future transactional media validation"),
        ],
    };
    Execution::success(&report)
}

fn run_cache_status(state_directory: &Path) -> Execution {
    let store = match StateStore::open(state_directory) {
        Ok(store) => store,
        Err(error) => {
            return internal_failure_with_code(
                DiagnosticCode::StateTransactionFailed,
                "failed to open persistent state",
                &error,
            );
        }
    };
    match store.cache_status() {
        Ok(status) => Execution::success(&status),
        Err(error) => internal_failure_with_code(
            DiagnosticCode::StateTransactionFailed,
            "failed to inspect cache state",
            &error,
        ),
    }
}

fn run_config(resolution: &ConfigurationResolution, command: ConfigCommand) -> Execution {
    match command {
        ConfigCommand::Validate => Execution::success(&serde_json::json!({
            "valid": true,
            "configuration_schema": crate::configuration::CONFIG_SCHEMA,
            "effective_policy_schema": resolution.policy.schema,
            "effective_configuration_digest": resolution
                .policy
                .fingerprints
                .effective_configuration,
            "evidence_policy_fingerprint": resolution.policy.fingerprints.evidence_policy,
            "loaded_source_count": resolution
                .sources
                .iter()
                .filter(|source| matches!(
                    source.status,
                    crate::configuration::ConfigurationSourceStatus::Loaded
                ))
                .count(),
        })),
        ConfigCommand::Show => Execution::success(resolution),
        ConfigCommand::Explain(arguments) => match resolution.explain(&arguments.setting) {
            Ok(explanation) => Execution::success(&explanation),
            Err(diagnostic) => Execution::failure(*diagnostic),
        },
    }
}

pub(super) fn artifact_reference(
    kind: &str,
    schema: &str,
    run_id: &str,
    path: &Path,
) -> ArtifactReference {
    ArtifactReference {
        kind: kind.to_owned(),
        schema: schema.to_owned(),
        run_id: Some(run_id.to_owned()),
        path: NativePath::from_path(path),
    }
}

pub(super) fn internal_failure(message: &str, error: &dyn std::fmt::Display) -> Execution {
    internal_failure_with_code(DiagnosticCode::InternalInvariantViolated, message, error)
}

pub(super) fn internal_failure_with_code(
    code: DiagnosticCode,
    message: &str,
    error: &dyn std::fmt::Display,
) -> Execution {
    Execution::failure(Diagnostic::new(
        code,
        DiagnosticSeverity::Fatal,
        DiagnosticClassification::Internal,
        DiagnosticImpact::BlocksCommand,
        format!("{message}: {error}"),
    ))
}

pub(super) fn interruption_execution(
    interruption: Option<Interruption>,
    run_id: Option<&str>,
) -> Execution {
    let (code, message) = match interruption {
        Some(Interruption::Terminate) => (
            DiagnosticCode::OperationTerminated,
            "the operation was terminated by SIGTERM",
        ),
        _ => (
            DiagnosticCode::OperationInterrupted,
            "the operation was interrupted by SIGINT",
        ),
    };
    let mut diagnostic = Diagnostic::new(
        code,
        DiagnosticSeverity::Error,
        DiagnosticClassification::Interruption,
        DiagnosticImpact::BlocksCommand,
        message,
    );
    diagnostic.context.run_id = run_id.map(str::to_owned);
    Execution::failure(diagnostic)
}
