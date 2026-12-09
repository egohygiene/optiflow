# Setup-only generation-limit overlays

Source checkpoint for [Optiflow #133](https://github.com/egohygiene/optiflow/issues/133),
December 8, 2026 (America/New_York). Immutable base:
`b0f5376866d38142ef441d87956fad0970fa8e33`.
Branch: `codex/133-explanation-setup-limits-20261208`.
[Draft #247](https://github.com/egohygiene/optiflow/pull/247) is open against that main.
Full functional/controls source: a347c123f5fae21e1181ec9c1fd9afb55a14c55b.
All17 intended paths read back exactly;582 unrelated predecessor blobs/modes are
preserved, with five additions and no deletions/mode changes. Independent final
static review found no definite blocker. This is source review, not runtime,
model, platform or release qualification.

## Result and authority

Configured file/environment limits precede explicit request/selection values
and setup-only CLI overrides. Missing limits have no defaults. Per-leaf bounds
and final output < context are checked before setup writes. No incomplete
selection is misrepresented as an embedded v1 request.

The complete legacy request retains both explicit values. The distinct closed
setup-selection.v1 can omit either limit. Every other setup field stays exact.
The pure resolver returns the existing complete Request and two path-free
numeric source explanations. Only the existing setup writer owns saved
request/profile/configuration/manifest/operator-lock bytes; its report schema
and six-file layout are unchanged.

Invocation still uses exact locked configuration/profile bytes. Its enabled
veto cannot rewrite setup input or grants. The optional state stays outside
the complete deterministic policy, both fingerprints and historical artifacts.

## Source owners

`src/configuration/explanation/setup.rs` owns pure numeric resolution.
The existing resolver owns file/environment capture and redacted explanation.
SetupLocal alone consumes that result; the existing setup writer and runtime
are unchanged. The new input schema is registered in `src/contracts.rs`.
No sibling dependency, provider, SDK, engine or download path is added.

The base had no AGENTS.md, Copilot instructions, CONTRIBUTING.md or local
SKILL.md. AI_CONSTITUTION.md, ADR-0003, actual configuration/MP4 conventions
and owners were read. ADR-0003 receives a proposed same-boundary resolution
detail; legacy decision/index migration is untouched.

## Authored controls

Eight pure controls cover complete-request typed bytes despite conflicting
config, optional selection/explicit leaves, per-leaf CLI priority, missing
defaults/default omission, individual/u64/final-pair bounds, closed/null/unknown
input, protected fields/enabled separation and path-free numeric provenance.

Four process-level CLI controls cover file/environment precedence and missing
null, whole deterministic-policy equality, invalid file/environment bounds/
canaries and actual setup dispatch followed by unchanged status under later
config. Fixtures are synthetic, with an inert executable, not a real model.

One setup/SDK control covers fresh profile/configuration/lock identity changes,
old-lock refusal for a changed profile, matching fresh preparation and retained
old-bundle inspection. Preparation invokes no provider.

All thirteen new test methods are **NOT RUN**. Prior fake-provider/native
receipts retain their original subjects/dates; they do not qualify this source.

## Limited inspection

Immutable source/diff, remote JSON/local-reference and exact Git blob/tree/mode
inspection are limited evidence. Root and a peer inspected the functional
identity/authority boundary. Generic code search returned incomplete empty
results even for known symbols; it is not absence evidence. Introduction
cohorts #244/#180, complete relevant current owners and available test sources
were inspected for affected typed literals.

## Deferred commands and acceptance

Executable qualification is deferred. These commands and all native/model
checks are **NOT RUN**:

```text
cargo test --locked --lib configuration::explanation::setup
cargo test --locked --lib explanation::ollama::tests::setup_limit_resolution
cargo test --locked --test cli_configuration setup_limit
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
git diff --check
```

Use the repository's Rustfmt 1.85 policy and declared build minimum. Official
JSON Schema/continuity engines, actual CLI/SDK and native/host/platform/offline/
model usefulness checks remain unexecuted. No CI, installation, acquisition,
inference, source-media mutation, upload, signing or release occurred.

Original #133 and Flow #88 acceptance remains open. This source does not
implement model/template overlays, an exporter, provider authentication, actual
weight identity, hardware/resource measurements or service egress isolation.
