use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum OutputFormat {
    #[default]
    Human,
    Json,
}

/// Analyze media collections and produce evidence-backed plans.
#[derive(Debug, Parser)]
#[command(
    author,
    version,
    about,
    propagate_version = true,
    after_long_help = "Stable exit codes:\n  0 success\n  1 internal failure\n  2 invalid input\n  3 partial success\n  4 required capability unavailable\n  5 stale or incompatible state\n  130 SIGINT\n  143 SIGTERM\n\nSee docs/cli-contract.md for the versioned outcome and stream contract."
)]
pub struct Cli {
    /// Override the persistent optiflow state directory.
    #[arg(long, global = true, value_name = "DIRECTORY")]
    pub state_directory: Option<PathBuf>,

    /// Select exactly one configuration file.
    #[arg(long, global = true, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Disable user, project, and explicitly selected configuration files.
    #[arg(long, global = true)]
    pub no_config: bool,

    /// Emit the primary command result as JSON.
    #[arg(long, global = true, conflicts_with = "output_format")]
    pub json: bool,

    /// Select the primary command-result format.
    #[arg(long, global = true, value_enum, value_name = "FORMAT")]
    pub output_format: Option<OutputFormat>,

    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    pub fn selected_output_format(&self) -> OutputFormat {
        if self.json {
            OutputFormat::Json
        } else {
            self.output_format.unwrap_or_default()
        }
    }

    pub fn command_name(&self) -> &'static str {
        match &self.command {
            Command::ReleaseContract => "release-contract",
            Command::Media(a) => a.command.name(),
            Command::Diagnostics(a) => match &a.command {
                DiagnosticsCommand::Preview { .. } => "diagnostics preview",
                DiagnosticsCommand::Bundle { .. } => "diagnostics bundle",
                DiagnosticsCommand::Inspect { .. } => "diagnostics inspect",
                DiagnosticsCommand::Doctor => "diagnostics doctor",
            },
            Command::Mp4Delivery(a) => a.command.name(),
            Command::Doctor => "doctor",
            Command::Explain(a) => match &a.command {
                ExplainCommand::SetupLocal(_) => "explain setup-local",
                ExplainCommand::SetupOptimizationLocal(_) => "explain setup-optimization-local",
                ExplainCommand::SetupArtifactLocal(_) => "explain setup-artifact-local",
                ExplainCommand::PrepareArtifact(_) => "explain prepare-artifact",
                ExplainCommand::AcceptArtifact(_) => "explain accept-artifact",
                ExplainCommand::InspectArtifact(_) => "explain inspect-artifact",
                ExplainCommand::PrepareOptimization(_) => "explain prepare-optimization",
                ExplainCommand::AcceptOptimization(_) => "explain accept-optimization",
                ExplainCommand::InspectOptimization(_) => "explain inspect-optimization",
                ExplainCommand::SetupStatus(_) => "explain setup-status",
                ExplainCommand::Invoke(_) => "explain invoke",
                ExplainCommand::Prepare(_) => "explain prepare",
                ExplainCommand::Accept(_) => "explain accept",
                ExplainCommand::Inspect(_) => "explain inspect",
            },
            Command::VideoFolder(a) => match &a.command {
                VideoFolderCommand::Profiles => "video-folder profiles",
                VideoFolderCommand::Preview(_) => "video-folder preview",
                VideoFolderCommand::Discover(_) => "video-folder discover",
                VideoFolderCommand::Run(_) => "video-folder run",
                VideoFolderCommand::Resume(_) => "video-folder resume",
                VideoFolderCommand::Status(_) => "video-folder status",
            },
            Command::Optimize(arguments) => match &arguments.command {
                OptimizeCommand::Discover(_) => "optimize discover",
                OptimizeCommand::Approve(_) => "optimize approve",
                OptimizeCommand::Run(_) => "optimize run",
                OptimizeCommand::Resume(_) => "optimize resume",
                OptimizeCommand::Status(_) => "optimize status",
            },
            Command::Replacement(arguments) => match &arguments.command {
                ReplacementCommand::FinalizePreview(_) => "replacement finalize-preview",
                ReplacementCommand::AuthorizeFinalization(_) => "replacement authorize-finalization",
                ReplacementCommand::Finalize(_) => "replacement finalize",
                ReplacementCommand::Review(_) => "replacement review",
                ReplacementCommand::ReviewVideo(_) => "replacement review-video",
                ReplacementCommand::ValidateVideo(_) => "replacement validate-video",
                ReplacementCommand::PlanVideo(_) => "replacement plan-video",
                ReplacementCommand::ApproveVideo(_) => "replacement approve-video",
                ReplacementCommand::ApplyVideo(_) => "replacement apply-video",
                ReplacementCommand::RestoreVideo(_) => "replacement restore-video",
                ReplacementCommand::StatusVideo(_) => "replacement status-video",
                ReplacementCommand::Approve(_) => "replacement approve",
                ReplacementCommand::Apply(_) => "replacement apply",
                ReplacementCommand::Status(_) => "replacement status",
                ReplacementCommand::Restore(_) => "replacement restore",
            },
            Command::Scan(_) => "scan",
            Command::Report(_) => "report",
            Command::Plan(_) => "plan",
            Command::Apply(_) => "apply",
            Command::Candidate(arguments) => match &arguments.command {
                CandidateCommand::Svg(a) => match &a.command {
                    SvgCandidateCommand::Plan(_) => "candidate svg plan",
                    SvgCandidateCommand::Produce(_) => "candidate svg produce",
                    SvgCandidateCommand::Status(_) => "candidate svg status",
                    SvgCandidateCommand::Recover(_) => "candidate svg recover",
                },
                CandidateCommand::Png(_) => "candidate png",
                CandidateCommand::Video(_) => "candidate video",
                CandidateCommand::Status(_) => "candidate status",
                CandidateCommand::Recover(_) => "candidate recover",
            },
            Command::Execution(arguments) => match &arguments.command {
                ExecutionCommand::Status(_) => "execution status",
                ExecutionCommand::Resume(_) => "execution resume",
                ExecutionCommand::Restore(_) => "execution restore",
                ExecutionCommand::Cleanup(_) => "execution cleanup",
                ExecutionCommand::Finalize(_) => "execution finalize",
                ExecutionCommand::AuthorizeFinalization(_) => "execution authorize-finalization",
            },
            Command::Cache(_) => "cache",
            Command::Config(arguments) => match &arguments.command {
                ConfigCommand::Validate => "config validate",
                ConfigCommand::Show => "config show",
                ConfigCommand::Explain(_) => "config explain",
            },
            Command::Extensions(arguments) => match &arguments.command {
                ExtensionsCommand::List(_) => "extensions list",
                ExtensionsCommand::Inspect(_) => "extensions inspect",
                ExtensionsCommand::Doctor(_) => "extensions doctor",
            },
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Explicit media selection/geometry/preview requests; no ordinary scan effects.
    Media(MediaArgs),
    /// Explicit local metadata support; never scans media or uploads a bundle.
    Diagnostics(DiagnosticsArgs),
    /// Describe compiled release interfaces without state or tool observation.
    ReleaseContract,
    /// Explicit lossy H264/AAC candidates; originals remain untouched.
    Mp4Delivery(Mp4DeliveryArgs),
    /// Optional advisory explanations of explicitly pinned report/plan records.
    Explain(ExplainArgs),
    /// Bounded source-preserving video folders with explicit v1/v2 requests.
    VideoFolder(VideoFolderArgs),
    /// Plan and inspect explicit serial PNG folders; source mutation requires qualification.
    Optimize(OptimizeArgs),
    /// Review and inspect restorable PNG replacement; mutation requires native qualification.
    Replacement(ReplacementArgs),
    /// Inspect optiflow's runtime and optional media tools.
    Doctor,

    /// Inventory files and prove exact duplicate groups without modifying inputs.
    Scan(ScanArgs),

    /// Render a stored scan report.
    Report(ReportArgs),

    /// Generate an immutable, review-only action plan.
    Plan(PlanArgs),

    /// Preview or execute explicitly approved exact-duplicate quarantine.
    Apply(ApplyArgs),

    /// Produce, inspect, or recover source-preserving PNG candidates.
    Candidate(CandidateArgs),

    /// Inspect and recover a bounded quarantine run.
    Execution(ExecutionArgs),

    /// Inspect the persistent analysis cache.
    Cache(CacheArgs),

    /// Validate and inspect the deterministic effective policy.
    Config(ConfigArgs),

    /// Inspect explicitly selected, operator-locked extension providers.
    Extensions(ExtensionsArgs),
}

#[derive(Debug, Args)]
pub struct DiagnosticsArgs {
    #[command(subcommand)]
    pub command: DiagnosticsCommand,
}
#[derive(Debug, Subcommand)]
pub enum DiagnosticsCommand {
    Preview {
        #[arg(long)]
        request: PathBuf,
    },
    Bundle {
        #[arg(long)]
        request: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
    Inspect {
        #[arg(long)]
        bundle: PathBuf,
    },
    Doctor,
}

#[derive(Debug, Args)]
pub struct ScanArgs {
    /// One or more files or directories to inventory.
    #[arg(required = true, num_args = 1.., value_name = "INPUT")]
    pub inputs: Vec<PathBuf>,

    /// Follow symbolic links during traversal.
    #[arg(long)]
    pub follow_symlinks: bool,

    /// Explicitly keep symbolic-link traversal disabled.
    #[arg(long, conflicts_with = "follow_symlinks")]
    pub no_follow_symlinks: bool,

    /// Include hidden files and hidden directory trees.
    #[arg(long)]
    pub include_hidden: bool,

    /// Explicitly exclude hidden files and directories.
    #[arg(long, conflicts_with = "include_hidden")]
    pub exclude_hidden: bool,

    /// Allow traversal to cross filesystem boundaries.
    #[arg(long)]
    pub cross_filesystems: bool,

    /// Explicitly stay on each input's origin filesystem.
    #[arg(long, conflicts_with = "cross_filesystems")]
    pub stay_on_filesystem: bool,

    /// Skip optional ffprobe metadata extraction.
    #[arg(long)]
    pub no_probe: bool,

    /// Explicitly enable optional ffprobe media inspection.
    #[arg(long, conflicts_with = "no_probe")]
    pub probe: bool,
}

impl ScanArgs {
    pub fn follow_symlinks_override(&self) -> Option<bool> {
        self.follow_symlinks
            .then_some(true)
            .or_else(|| self.no_follow_symlinks.then_some(false))
    }

    pub fn include_hidden_override(&self) -> Option<bool> {
        self.include_hidden
            .then_some(true)
            .or_else(|| self.exclude_hidden.then_some(false))
    }

    pub fn cross_filesystems_override(&self) -> Option<bool> {
        self.cross_filesystems
            .then_some(true)
            .or_else(|| self.stay_on_filesystem.then_some(false))
    }

    pub fn probe_media_override(&self) -> Option<bool> {
        self.no_probe
            .then_some(false)
            .or_else(|| self.probe.then_some(true))
    }
}

#[derive(Debug, Args)]
pub struct ReportArgs {
    /// Scan run identifier or path to a report JSON file.
    #[arg(value_name = "RUN")]
    pub run: String,
}

#[derive(Debug, Args)]
pub struct PlanArgs {
    #[command(subcommand)]
    pub command: PlanCommand,
}

#[derive(Debug, Subcommand)]
pub enum PlanCommand {
    /// Propose review actions for byte-identical duplicate groups.
    ExactDuplicates(ExactDuplicatePlanArgs),
    /// Select exact paths and capture a new immutable execution plan.
    Execution(ExecutionPlanArgs),
    /// Record explicit approval of a reviewed plan fingerprint.
    Approve(ApproveArgs),
}

#[derive(Debug, Args)]
pub struct ExecutionPlanArgs {
    #[arg(long, value_name = "FILE")]
    pub keep: PathBuf,
    #[arg(long, required = true, action = clap::ArgAction::Append, value_name = "FILE")]
    pub candidate: Vec<PathBuf>,
    #[arg(long, required = true, action = clap::ArgAction::Append, value_name = "DIRECTORY")]
    pub root: Vec<PathBuf>,
    /// Restrict selection to these subtrees; defaults to the declared roots.
    #[arg(long, action = clap::ArgAction::Append, value_name = "DIRECTORY")]
    pub subtree: Vec<PathBuf>,
    /// Existing quarantine directory outside all source roots.
    #[arg(long, value_name = "DIRECTORY")]
    pub quarantine: PathBuf,
    #[arg(long, default_value_t = 100)]
    pub max_actions: u64,
    #[arg(long, default_value_t = 1_073_741_824)]
    pub max_in_flight_bytes: u64,
    #[arg(long, default_value_t = 268_435_456)]
    pub reserve_bytes: u64,
    #[arg(long, value_name = "FILE")]
    pub output: PathBuf,
}

#[derive(Debug, Args)]
pub struct ApproveArgs {
    #[arg(long, value_name = "FILE")]
    pub plan: PathBuf,
    /// Copy the exact fingerprint from the plan you reviewed.
    #[arg(long)]
    pub fingerprint: String,
    /// Local audit label; this is not cryptographic authentication.
    #[arg(long)]
    pub approved_by: String,
    #[arg(long, value_name = "FILE")]
    pub output: PathBuf,
}

#[derive(Debug, Args)]
pub struct ApplyArgs {
    #[arg(long, value_name = "FILE")]
    pub plan: PathBuf,
    #[arg(long, value_name = "FILE")]
    pub approval: Option<PathBuf>,
    /// Preview only. Omit to execute the approved bounded quarantine transaction.
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Debug, Args)]
pub struct CandidateArgs {
    #[command(subcommand)]
    pub command: CandidateCommand,
}

#[derive(Debug, Subcommand)]
pub enum CandidateCommand {
    /// Optional pinned source-preserving SVG candidate workflow.
    Svg(CandidateSvgArgs),
    /// Explicit source-preserving video request; profile is selected by its schema.
    Video(VideoRequestArgs),
    /// Produce an independently validated PNG candidate from an explicit source.
    Png(CandidatePngArgs),
    /// Inspect a candidate set without changing it.
    Status(CandidateSetArgs),
    /// Discard only an owned abandoned staging set, or inspect a committed set.
    Recover(CandidateSetArgs),
}


#[derive(Debug, Args)]
pub struct CandidateSvgArgs {
    #[command(subcommand)]
    pub command: SvgCandidateCommand,
}
#[derive(Debug, Subcommand)]
pub enum SvgCandidateCommand {
    /// Observe explicit source/tool pins and write a new immutable plan; launch no tools.
    Plan(SvgPlanArgs),
    /// Produce a separate candidate only after independent structural/render validation.
    Produce(SvgProduceArgs),
    /// Inspect committed bytes without re-running tools or touching the source.
    Status(CandidateSetArgs),
    /// Inspect retained work conservatively; no automatic cleanup or promotion.
    Recover(CandidateSetArgs),
}
#[derive(Debug, Args)]
pub struct SvgPlanArgs {
    #[arg(long, value_name = "FILE")]
    pub request: PathBuf,
    #[arg(long, value_name = "NEW-FILE")]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct SvgProduceArgs {
    #[arg(long, value_name = "FILE")]
    pub plan: PathBuf,
}

#[derive(Debug, Args)]
pub struct CandidatePngArgs {
    /// Exact source PNG to read without following symlinks.
    #[arg(long, value_name = "FILE")]
    pub source: PathBuf,
    /// Exact OxiPNG v10.2.1 executable; PATH discovery is disabled.
    #[arg(long, value_name = "FILE")]
    pub oxipng: PathBuf,
}

#[derive(Debug, Args)]
pub struct CandidateSetArgs {
    /// Canonical UUID of the candidate set.
    #[arg(long, value_name = "UUID")]
    pub id: String,
}

#[derive(Debug, Args)]
pub struct ExecutionArgs {
    #[command(subcommand)]
    pub command: ExecutionCommand,
}

#[derive(Debug, Subcommand)]
pub enum ExecutionCommand {
    /// Read-only journal report; never classifies or cleans ambiguous work.
    Status(ExecutionStatusArgs),
    /// Continue only verified, untouched actions from an interrupted run.
    Resume(ExecutionRecoveryArgs),
    /// Return one committed action to its original path without overwriting.
    Restore(ExecutionRestoreArgs),
    /// Remove an empty owned namespace after every action is restored.
    Cleanup(ExecutionRecoveryArgs),
    /// Preview explicitly selected retained copies; --commit requires separate authorization.
    Finalize(ExecutionFinalizeArgs),
    /// Bind a reviewed finalization preview fingerprint to a local audit label.
    AuthorizeFinalization(ExecutionFinalizeAuthorizeArgs),
}

#[derive(Debug, Args)]
pub struct ExecutionFinalizeArgs {
    #[arg(long, value_name = "FILE")]
    pub plan: PathBuf,
    #[arg(long, value_name = "FILE")]
    pub approval: PathBuf,
    /// Irreversible mode requires both the reviewed preview and authorization.
    #[arg(long)]
    pub commit: bool,
    #[arg(
        long,
        value_name = "UUID",
        required_unless_present = "commit",
        conflicts_with = "commit"
    )]
    pub run: Option<String>,
    #[arg(long, action = clap::ArgAction::Append, value_name = "ACTION-ID", required_unless_present = "commit", conflicts_with = "commit")]
    pub action: Vec<String>,
    #[arg(
        long,
        value_name = "FILE",
        required_unless_present = "commit",
        conflicts_with = "commit"
    )]
    pub output: Option<PathBuf>,
    #[arg(long, value_name = "FILE", requires = "commit")]
    pub preview: Option<PathBuf>,
    #[arg(long, value_name = "FILE", requires = "commit")]
    pub authorization: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct ExecutionFinalizeAuthorizeArgs {
    #[arg(long, value_name = "FILE")]
    pub plan: PathBuf,
    #[arg(long, value_name = "FILE")]
    pub preview: PathBuf,
    #[arg(long)]
    pub fingerprint: String,
    #[arg(long)]
    pub approved_by: String,
    #[arg(long, value_name = "FILE")]
    pub output: PathBuf,
}

#[derive(Debug, Args)]
pub struct ExecutionStatusArgs {
    #[arg(long, value_name = "UUID")]
    pub run: String,
}

#[derive(Debug, Args)]
pub struct ExecutionRecoveryArgs {
    #[arg(long, value_name = "FILE")]
    pub plan: PathBuf,
    #[arg(long, value_name = "FILE")]
    pub approval: PathBuf,
    #[arg(long, value_name = "UUID")]
    pub run: String,
}

#[derive(Debug, Args)]
pub struct ExecutionRestoreArgs {
    #[command(flatten)]
    pub recovery: ExecutionRecoveryArgs,
    #[arg(long, value_name = "ACTION-ID")]
    pub action: String,
}

#[derive(Debug, Args)]
pub struct ExactDuplicatePlanArgs {
    /// Scan run identifier or path to a report JSON file.
    #[arg(long, value_name = "RUN")]
    pub run: String,

    /// Write the plan to this path instead of the run artifact directory.
    #[arg(long, value_name = "FILE")]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct CacheArgs {
    #[command(subcommand)]
    pub command: CacheCommand,
}

#[derive(Debug, Subcommand)]
pub enum CacheCommand {
    /// Show cache location, entry count, and database size.
    Status,
}

#[derive(Debug, Args)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub command: ConfigCommand,
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    /// Validate all selected sources and the effective policy.
    Validate,

    /// Show the fully resolved policy, provenance, and fingerprints.
    Show,

    /// Explain one canonical setting path.
    Explain(ConfigExplainArgs),
}

#[derive(Debug, Args)]
pub struct ConfigExplainArgs {
    /// Canonical setting path, such as output.format.
    #[arg(value_name = "SETTING")]
    pub setting: String,
}

#[derive(Debug, Args)]
pub struct ExtensionsArgs {
    #[command(subcommand)]
    pub command: ExtensionsCommand,
}

#[derive(Debug, Subcommand)]
pub enum ExtensionsCommand {
    /// List explicitly selected providers and their availability.
    List(ExtensionSourcesArgs),

    /// Inspect one explicitly selected provider, manifest, and operator lock.
    Inspect(ExtensionInspectArgs),

    /// Diagnose compatibility, authorization, and precedence resolution.
    Doctor(ExtensionSourcesArgs),
}

#[derive(Debug, Args)]
pub struct ExtensionSourcesArgs {
    /// Add one exact extension manifest file; no directory or PATH discovery occurs.
    #[arg(long = "manifest", required = true, action = clap::ArgAction::Append, value_name = "FILE")]
    pub manifests: Vec<PathBuf>,

    /// Add the matching operator-owned lock file.
    #[arg(long = "lock", required = true, action = clap::ArgAction::Append, value_name = "FILE")]
    pub locks: Vec<PathBuf>,
}

#[derive(Debug, Args)]
pub struct ExtensionInspectArgs {
    /// Qualified extension identifier to inspect.
    #[arg(value_name = "EXTENSION_ID")]
    pub extension_id: String,

    #[command(flatten)]
    pub sources: ExtensionSourcesArgs,
}

#[derive(Debug, Args)]
pub struct ReplacementArgs {
    #[command(subcommand)]
    pub command: ReplacementCommand,
}
#[derive(Debug, Subcommand)]
pub enum ReplacementCommand {
    FinalizePreview(ReplacementFinalizationPreviewArgs),
    AuthorizeFinalization(ReplacementFinalizationAuthorizeArgs),
    Finalize(ReplacementFinalizationCommitArgs),
    Review(ReplacementReviewArgs),
    ReviewVideo(VideoReplacementReviewArgs),
    ValidateVideo(VideoValidationArgs),
    PlanVideo(VideoPlanArgs),
    ApproveVideo(ReplacementApproveArgs),
    ApplyVideo(ReplacementMutationArgs),
    RestoreVideo(ReplacementMutationArgs),
    StatusVideo(ReplacementPlanArgs),
    Approve(ReplacementApproveArgs),
    Apply(ReplacementMutationArgs),
    Status(ReplacementPlanArgs),
    Restore(ReplacementMutationArgs),
}
#[derive(Debug,Args)]
pub struct ReplacementFinalizationPreviewArgs{
    #[arg(long)]pub plan:PathBuf,
    #[arg(long)]pub approval:PathBuf,
    #[arg(long)]pub output:PathBuf,
}
#[derive(Debug,Args)]
pub struct ReplacementFinalizationAuthorizeArgs{
    #[arg(long)]pub preview:PathBuf,
    #[arg(long)]pub fingerprint:String,
    #[arg(long)]pub approved_by:String,
    #[arg(long)]pub output:PathBuf,
}
#[derive(Debug,Args)]
pub struct ReplacementFinalizationCommitArgs{
    #[arg(long)]pub plan:PathBuf,
    #[arg(long)]pub approval:PathBuf,
    #[arg(long)]pub preview:PathBuf,
    #[arg(long)]pub authorization:PathBuf,
}
#[derive(Debug, Args)]
pub struct ReplacementReviewArgs {
    #[arg(long)]
    pub source: PathBuf,
    #[arg(long)]
    pub candidate_set: PathBuf,
    #[arg(long)]
    pub retention: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
    #[arg(long, default_value_t = 16_777_216)]
    pub maximum_file_bytes: u64,
    #[arg(long, default_value_t = 67_108_864)]
    pub reserve_bytes: u64,
}
#[derive(Debug, Args)]
pub struct ReplacementPlanArgs {
    #[arg(long)]
    pub plan: PathBuf,
}
#[derive(Debug, Args)]
pub struct ReplacementApproveArgs {
    #[arg(long)]
    pub plan: PathBuf,
    #[arg(long)]
    pub approved_by: String,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct ReplacementMutationArgs {
    #[arg(long)]
    pub plan: PathBuf,
    #[arg(long)]
    pub approval: PathBuf,
}

#[derive(Debug, Args)]
pub struct OptimizeArgs {
    #[command(subcommand)]
    pub command: OptimizeCommand,
}
#[derive(Debug, Subcommand)]
pub enum OptimizeCommand {
    Discover(OptimizeDiscoverArgs),
    Approve(OptimizeApproveArgs),
    Run(OptimizeRunArgs),
    Resume(OptimizeRunArgs),
    Status(OptimizeRunArgs),
}
#[derive(Debug, Args)]
pub struct OptimizeDiscoverArgs {
    #[arg(long)]
    pub request: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct OptimizeApproveArgs {
    #[arg(long)]
    pub request: PathBuf,
    #[arg(long)]
    pub inventory: PathBuf,
    #[arg(long)]
    pub approved_by: String,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct OptimizeRunArgs {
    #[arg(long)]
    pub request: PathBuf,
    #[arg(long)]
    pub inventory: PathBuf,
    #[arg(long)]
    pub approval: PathBuf,
}

#[derive(Debug, Args)]
pub struct VideoRequestArgs {
    #[arg(long)]
    pub request: PathBuf,
}
#[derive(Debug, Args)]
pub struct Mp4DeliveryArgs {
    #[command(subcommand)]
    pub command: Mp4DeliveryCommand,
}
#[derive(Debug, Subcommand)]
pub enum Mp4DeliveryCommand {
    /// Describe the compiled, unqualified source profile without tool observation.
    Profiles,
    /// Describe typed MP4 input/output and preservation constraints without I/O.
    Capabilities,
    /// Observe an explicit selected MP4 input reference without native tools.
    InputReference(Mp4InspectArgs),
    /// Bind input, resolved plan and explicit consumer/unchanged policies.
    PrepareHandoff(Mp4PrepareHandoffArgs),
    /// Run a frozen prepared handoff from --request; settings overrides refuse.
    RunHandoff(Mp4RequestArgs),
    /// Reobserve a handoff using an externally retained semantic digest.
    HandoffStatus(Mp4HandoffStatusArgs),
    /// Independently inspect one bounded MP4 without native tools.
    Inspect(Mp4InspectArgs),
    /// Bind a closed request, source and tools without invoking providers.
    Plan(Mp4RequestArgs),
    /// Produce a private technically validated candidate; quality review is separate.
    Run(Mp4RequestArgs),
    /// Resolve configuration/request/CLI settings without media or tool observation.
    Resolve(Mp4RequestArgs),
    /// Observe read-only source/tool/storage prerequisites without starting providers.
    Preflight(Mp4RequestArgs),
    /// Reobserve a private artifact using an externally retained pin JSON file.
    Status(Mp4PinArgs),
    /// Discover bounded MP4 folder inputs without creating workspaces or running tools.
    FolderPreview(Mp4RequestArgs),
    /// Start a fresh serial folder journal and dedicated artifact store.
    FolderRun(Mp4RequestArgs),
    /// Reconcile current inputs/tools and continue only never-started folder work.
    FolderResume(Mp4RequestArgs),
    /// Resolve a folder template without discovery or provider execution.
    FolderResolve(Mp4RequestArgs),
    /// Read retained folder results without replay or original/tool observation.
    FolderStatus(VideoFolderStatusArgs),
    /// Compare reconciled retained outcomes and explain continuation barriers.
    FolderSummary(VideoFolderStatusArgs),
}
impl Mp4DeliveryCommand {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Capabilities => "mp4-delivery capabilities",
            Self::InputReference(_) => "mp4-delivery input-reference",
            Self::PrepareHandoff(_) => "mp4-delivery prepare-handoff",
            Self::RunHandoff(_) => "mp4-delivery run-handoff",
            Self::HandoffStatus(_) => "mp4-delivery handoff-status",
            Self::FolderSummary(_) => "mp4-delivery folder-summary",
            Self::Preflight(_) => "mp4-delivery preflight",
            Self::Profiles => "mp4-delivery profiles",
            Self::Inspect(_) => "mp4-delivery inspect",
            Self::Plan(_) => "mp4-delivery plan",
            Self::Run(_) => "mp4-delivery run",
            Self::Resolve(_) => "mp4-delivery resolve",
            Self::Status(_) => "mp4-delivery status",
            Self::FolderPreview(_) => "mp4-delivery folder-preview",
            Self::FolderRun(_) => "mp4-delivery folder-run",
            Self::FolderResume(_) => "mp4-delivery folder-resume",
            Self::FolderResolve(_) => "mp4-delivery folder-resolve",
            Self::FolderStatus(_) => "mp4-delivery folder-status",
        }
    }
}
impl Mp4DeliveryCommand {
    pub fn uses_configuration(&self) -> bool {
        matches!(
            self,
            Self::Plan(_)
                | Self::Run(_)
                | Self::Resolve(_)
                | Self::Preflight(_)
                | Self::FolderPreview(_)
                | Self::FolderRun(_)
                | Self::FolderResume(_)
                | Self::FolderResolve(_)
                | Self::PrepareHandoff(_)
        )
    }
}
#[derive(Debug, Args)]
pub struct Mp4RequestArgs {
    #[arg(long)]
    pub request: PathBuf,
    /// Explicit versioned JSON settings patch with final precedence.
    #[arg(long)]
    pub settings: Option<PathBuf>,
    /// New private JSONL operational log, only for run/folder-run/folder-resume.
    #[arg(long)]
    pub event_log: Option<PathBuf>,
    #[arg(long, requires = "event_log")]
    pub maximum_events: Option<u64>,
    #[arg(long, requires = "event_log")]
    pub maximum_event_bytes: Option<u64>,
}
#[derive(Debug, Args)]
pub struct Mp4InspectArgs {
    #[arg(long)]
    pub source: PathBuf,
    #[arg(long)]
    pub maximum_input_bytes: u64,
}
#[derive(Debug, Args)]
pub struct Mp4PinArgs {
    #[arg(long)]
    pub pin: PathBuf,
}
#[derive(Debug, Args)]
pub struct Mp4PrepareHandoffArgs {
    #[command(flatten)]
    pub selection: Mp4RequestArgs,
    #[arg(long)]
    pub input_reference: PathBuf,
    #[arg(long)]
    pub consumer: PathBuf,
    #[arg(long,value_parser=["refuse","keep_original"])]
    pub unchanged_policy: String,
}
#[derive(Debug, Args)]
pub struct Mp4HandoffStatusArgs {
    #[arg(long)]
    pub handoff: PathBuf,
    #[arg(long)]
    pub handoff_blake3: String,
}
#[derive(Debug, Args)]
pub struct VideoFolderArgs {
    #[command(subcommand)]
    pub command: VideoFolderCommand,
}
#[derive(Debug, Subcommand)]
pub enum VideoFolderCommand {
    Profiles,
    Preview(VideoRequestArgs),
    Discover(VideoRequestArgs),
    Run(VideoRequestArgs),
    Resume(VideoRequestArgs),
    Status(VideoFolderStatusArgs),
}
#[derive(Debug, Args)]
pub struct VideoFolderStatusArgs {
    #[arg(long)]
    pub run_directory: PathBuf,
}

#[derive(Debug, Args)]
pub struct VideoReplacementReviewArgs {
    #[arg(long)]
    pub source: PathBuf,
    #[arg(long)]
    pub candidate_set: PathBuf,
    #[arg(long)]
    pub artifact_schema: String,
    #[arg(long)]
    pub video_policy: String,
    #[arg(long)]
    pub retention: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
}

#[derive(Debug, Args)]
pub struct ExplainArgs {
    #[command(subcommand)]
    pub command: ExplainCommand,
}
#[derive(Debug, Subcommand)]
pub enum ExplainCommand {
    SetupLocal(ExplanationSetupArgs),
    SetupOptimizationLocal(ExplanationSetupArgs),
    SetupArtifactLocal(ExplanationSetupArgs),
    PrepareArtifact(ArtifactExplanationPrepareArgs),
    AcceptArtifact(ArtifactExplanationAcceptArgs),
    InspectArtifact(ArtifactExplanationInspectArgs),
    PrepareOptimization(OptimizationExplanationPrepareArgs),
    AcceptOptimization(OptimizationExplanationAcceptArgs),
    InspectOptimization(OptimizationExplanationInspectArgs),
    SetupStatus(ExplanationSetupStatusArgs),
    Invoke(ExplanationInvokeArgs),
    Prepare(ExplanationPrepareArgs),
    Accept(ExplanationAcceptArgs),
    Inspect(ExplanationInspectArgs),
}

#[derive(Debug, Args)]
pub struct ArtifactExplanationInputs {
    /// Explicit committed candidate kind; never auto-detect or optimize.
    #[arg(long, value_parser = ["png", "svg", "ffv1"])]
    pub kind: String,
    #[arg(long)]
    pub directory: PathBuf,
    /// Independently retained full marker BLAKE3, not computed as approval here.
    #[arg(long)]
    pub marker_blake3: String,
    #[arg(long)]
    pub evidence_blake3: String,
}
#[derive(Debug, Args)]
pub struct ArtifactExplanationPrepareArgs {
    #[command(flatten)]
    pub inputs: ArtifactExplanationInputs,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct ArtifactExplanationAcceptArgs {
    #[command(flatten)]
    pub inputs: ArtifactExplanationInputs,
    #[arg(long)]
    pub packet: PathBuf,
    #[arg(long)]
    pub candidate: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct ArtifactExplanationInspectArgs {
    #[command(flatten)]
    pub inputs: ArtifactExplanationInputs,
    #[arg(long)]
    pub packet: PathBuf,
    #[arg(long)]
    pub candidate: PathBuf,
    #[arg(long)]
    pub sidecar: PathBuf,
}
#[derive(Debug, Args)]
pub struct OptimizationExplanationInputs {
    /// Explicit existing private MP4 folder run; no source-folder discovery.
    #[arg(long)]
    pub directory: PathBuf,
    #[arg(long)]
    pub request_blake3: String,
    #[arg(long)]
    pub inventory_blake3: String,
}
#[derive(Debug, Args)]
pub struct OptimizationExplanationPrepareArgs {
    #[command(flatten)]
    pub inputs: OptimizationExplanationInputs,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct OptimizationExplanationAcceptArgs {
    #[command(flatten)]
    pub inputs: OptimizationExplanationInputs,
    #[arg(long)]
    pub packet: PathBuf,
    #[arg(long)]
    pub candidate: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct OptimizationExplanationInspectArgs {
    #[command(flatten)]
    pub inputs: OptimizationExplanationInputs,
    #[arg(long)]
    pub packet: PathBuf,
    #[arg(long)]
    pub candidate: PathBuf,
    #[arg(long)]
    pub sidecar: PathBuf,
}

#[derive(Debug, Args)]
pub struct ExplanationInputs {
    #[arg(long)]
    pub report: PathBuf,
    #[arg(long)]
    pub report_blake3: String,
    #[arg(long, requires = "plan_blake3")]
    pub plan: Option<PathBuf>,
    #[arg(long, requires = "plan")]
    pub plan_blake3: Option<String>,
}
#[derive(Debug, Args)]
pub struct ExplanationPrepareArgs {
    #[command(flatten)]
    pub inputs: ExplanationInputs,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct ExplanationAcceptArgs {
    #[command(flatten)]
    pub inputs: ExplanationInputs,
    #[arg(long)]
    pub packet: PathBuf,
    #[arg(long)]
    pub candidate: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Debug, Args)]
pub struct ExplanationInspectArgs {
    #[command(flatten)]
    pub inputs: ExplanationInputs,
    #[arg(long)]
    pub packet: PathBuf,
    #[arg(long)]
    pub candidate: PathBuf,
    #[arg(long)]
    pub sidecar: PathBuf,
}

#[derive(Debug, Args)]
pub struct ExplanationInvokeArgs {
    /// Permit or veto this explicit invocation; the SDK configuration/lock still applies.
    #[arg(long, action = clap::ArgAction::Set, value_name = "BOOL")]
    pub enabled: Option<bool>,
    #[arg(long)]
    pub manifest: PathBuf,
    #[arg(long)]
    pub lock: PathBuf,
    #[arg(long)]
    pub profile: PathBuf,
    #[arg(long)]
    pub packet: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
    #[arg(long)]
    pub sdk_result_output: PathBuf,
}

#[derive(Debug, Args)]
pub struct VideoValidationArgs {
    #[arg(long)]
    pub request: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
}

#[derive(Debug, Args)]
pub struct VideoPlanArgs {
    #[arg(long)]
    pub request: PathBuf,
    #[arg(long)]
    pub output: PathBuf,
    #[arg(long, default_value_t = 134_217_728)]
    pub reserve_bytes: u64,
}

#[derive(Debug, Args)]
pub struct ExplanationSetupArgs {
    /// Complete setup request or opt-in selection with optional generation limits.
    #[arg(long)]
    pub request: PathBuf,
    #[arg(long)]
    pub output_directory: PathBuf,
    /// Override the resolved setup context limit; does not affect later invocation.
    #[arg(long, value_parser = clap::value_parser!(u64).range(512..=32_768))]
    pub context_tokens: Option<u64>,
    /// Override the resolved setup output limit; it must remain below context.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=2048))]
    pub output_tokens: Option<u64>,
}
#[derive(Debug, Args)]
pub struct ExplanationSetupStatusArgs {
    #[arg(long)]
    pub directory: PathBuf,
}


#[derive(Debug, Args)]
pub struct MediaArgs {
    #[command(subcommand)]
    pub command: MediaCommand,
}
#[derive(Debug, Subcommand)]
pub enum MediaCommand {
    /// Read-only source/preview/tool/resource preparation for an explicit comparison.
    PreviewComparePlan {
        #[arg(long)] request:PathBuf,
    },
    /// Generate native transformed-source traces and selected before/after PNGs.
    PreviewCompareRun {
        #[arg(long)] request:PathBuf,
    },
    /// Read the separately pinned comparison without a fresh native decode.
    PreviewCompareStatus {
        #[arg(long)] pin:PathBuf,
    },
    /// Read-only exact source/tool binding for a selected short preview.
    PreviewPlan {
        #[arg(long)] request: PathBuf,
    },
    /// Explicit guarded native short-preview processing; never replaces a source.
    PreviewRun {
        #[arg(long)] request: PathBuf,
    },
    /// Inspect retained private preview bytes using an independently selected pin.
    PreviewStatus {
        #[arg(long)] pin: PathBuf,
    },
    /// Resolve explicit source geometry without reading media or running a provider.
    GeometryPlan {
        #[arg(long)]
        request: PathBuf,
    },
    /// Resolve explicit backend/container/fallback declarations without probing tools.
    BackendPlan {
        #[arg(long)]
        request: PathBuf,
    },
}
impl MediaCommand {
    pub fn name(&self) -> &'static str {
        match self {
            Self::BackendPlan { .. } => "media backend-plan",
            Self::GeometryPlan { .. } => "media geometry-plan",
            Self::PreviewPlan { .. } => "media preview-plan",
            Self::PreviewComparePlan { .. } => "media preview-compare-plan",
            Self::PreviewCompareRun { .. } => "media preview-compare-run",
            Self::PreviewCompareStatus { .. } => "media preview-compare-status",
            Self::PreviewRun { .. } => "media preview-run",
            Self::PreviewStatus { .. } => "media preview-status",
        }
    }
}
#[cfg(test)]
mod media_cli_tests {
    use super::*;
    #[test]
    fn backend_plan_has_only_a_selected_request_not_arbitrary_encoder_flags() {
        let cli=Cli::try_parse_from(["optiflow","media","backend-plan","--request","declared backend.json","--json"]).unwrap();
        assert_eq!(cli.command_name(),"media backend-plan");
        assert!(Cli::try_parse_from(["optiflow","media","backend-plan"]).is_err());
        assert!(Cli::try_parse_from(["optiflow","media","backend-plan","--request","r","--encoder","sh"]).is_err());
    }
}


#[cfg(test)]
mod geometry_cli_tests {
    use super::*;
    #[test]
    fn geometry_cli_requires_its_frozen_document_and_refuses_filter_strings() {
        let cli=Cli::try_parse_from(["optiflow","media","geometry-plan","--request","geometry.json","--json"]).unwrap();
        assert_eq!(cli.command_name(),"media geometry-plan");
        assert!(Cli::try_parse_from(["optiflow","media","geometry-plan"]).is_err());
        assert!(Cli::try_parse_from(["optiflow","media","geometry-plan","--request","r","--filter","crop=1:1"]).is_err());
    }
}


#[cfg(test)]
mod preview_cli_tests {
    use super::*;
    #[test]
    fn preview_processing_and_retained_inspection_are_explicit_separate_commands() {
        for command in ["preview-plan","preview-run"] {
            let cli=Cli::try_parse_from(["optiflow","media",command,"--request","preview.json","--json"]).unwrap();
            assert!(cli.command_name().starts_with("media preview-"));
            assert!(Cli::try_parse_from(["optiflow","media",command,"--request","p","--encoder","h264_mediacodec"]).is_err());
        }
        assert!(Cli::try_parse_from(["optiflow","media","preview-status","--pin","receipt-pin.json"]).is_ok());
        assert!(Cli::try_parse_from(["optiflow","media","preview-status","--request","p"]).is_err());
    }
}

#[cfg(test)]
mod preview_comparison_cli_tests{
    use super::*;
    #[test]
    fn comparison_actions_require_only_their_selected_documents(){
        for action in ["preview-compare-plan","preview-compare-run"]{
            assert!(Cli::try_parse_from(["optiflow","media",action]).is_err());
            let args=["optiflow","media",action,"--request","private comparison.json","--json"];
            assert!(Cli::try_parse_from(args).is_ok());
            for flag in ["--filter","--encoder","--publish","--open","--replace"]{
                assert!(Cli::try_parse_from(args.into_iter().chain([flag])).is_err());
            }
        }
        assert!(Cli::try_parse_from(["optiflow","media","preview-compare-status"]).is_err());
        assert!(Cli::try_parse_from(["optiflow","media","preview-compare-status","--pin","selected pin.json","--json"]).is_ok());
    }
}
