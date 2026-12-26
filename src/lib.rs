//! Safe, read-only media inventory and exact-duplicate planning.
#![recursion_limit = "256"]

pub mod adapters;
pub mod app;
pub mod artifact_set;
pub mod candidate_artifact;
pub mod cli;
pub mod configuration;
pub mod contracts;
pub mod diagnostics;
pub mod discovery;
pub mod domain;
pub mod duplicates;
pub mod execution;
pub mod explanation;
pub mod extensions;
pub mod filesystem;
pub mod hashing;
pub mod inventory;
pub mod media_profiles;
pub mod media_backend;
pub mod media_geometry;
pub mod mp4_delivery;
pub mod observation;
pub mod outcome;
pub mod planning;
pub mod png_candidate;
pub mod png_production;
pub mod png_validation;
pub mod release_contract;
pub mod render;
pub mod reports;
pub mod signals;
pub mod state;
pub mod subprocess;
pub mod svg_candidate;
mod timestamp;
pub mod video_artifact;
pub(crate) mod video_budget;
pub mod video_candidate;
pub mod video_container;
pub mod video_folder;
pub(crate) mod video_io;
pub mod video_observation;
pub mod video_probe;
pub mod video_production;
pub(crate) mod video_profile;
pub mod video_sandbox;

use crate::cli::Cli;
use crate::signals::SignalState;

/// Execute one parsed optiflow command.
pub fn run(
    cli: Cli,
    signals: &SignalState,
) -> (crate::outcome::CommandResult, crate::cli::OutputFormat) {
    app::run(cli, signals)
}

pub(crate) mod record_io;
