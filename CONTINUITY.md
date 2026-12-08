---
schema_version: "aether.repository-continuity/v1"
repository:
  id: "egohygiene/optiflow"
  visibility: "public"
  default_branch: "main"
  continuity_path: "CONTINUITY.md"
document:
  status: "active"
  updated_at: "2026-12-08T00:15:26Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: "Hand off one explicit explanation invocation configuration gate with unchanged SDK and deterministic policy authority."
  includes: ["Existing source precedence, redacted AI-only diagnostics, early disabled veto and authored controls."]
  excludes: ["Model/template/resource overlays, application telemetry, actual model/executable qualification, native/release promotion and historical receipt rewriting."]
  precedence: ["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"]
  canonical_sources: ["docs/configuration.md","docs/evidence-explanations.md","docs/work/133/INVOCATION-GATE-2026-12-07.md","src/configuration/explanation.rs","src/configuration/resolver.rs","src/app/explanation_commands.rs","https://github.com/egohygiene/optiflow/issues/133","docs/work/231/VALIDATION.md"]
work:
  objective: "Resolve a bounded optional runtime-invocation gate without enabling AI on ordinary commands or weakening the operator lock."
  success_conditions: ["False vetoes explicit invocation before subject/output processing; configuration I/O and CLI syntax remain required.","AI-only changes leave serialized EffectivePolicyV1 and both fingerprints unchanged.","Execute new CLI/configuration and disabled-lock controls before acceptance."]
  active_issue:
    provider: "github"
    id: "egohygiene/optiflow#133"
    url: "https://github.com/egohygiene/optiflow/issues/133"
  next:
    kind: "action"
    id: "optiflow-133-review-and-execute-invocation-gate"
    description: "Review the exact draft, compile and exercise source precedence, redaction, disabled-path/canary and SDK-lock controls; repair observed failures."
    readiness: "blocked"
    references: ["https://github.com/egohygiene/optiflow/issues/133","docs/work/133/INVOCATION-GATE-2026-12-07.md"]
    depends_on: ["working-executor"]
state:
  base:
    revision: "a80adb21ab3b64173b5884471389ce64847abd09"
    ref: "a80adb21ab3b64173b5884471389ce64847abd09"
    verified_at: "2026-12-08T00:15:26Z"
  candidate:
    branch: "codex/133-invocation-gate-20261207"
    revision: null
    pull_request: null
    handoff_state: "in-progress"
  live:
    status: "verified"
    observed_at: "2026-12-08T00:15:26Z"
    default_branch_revision: "a80adb21ab3b64173b5884471389ce64847abd09"
    issue_state: "open"
    pull_request_state: "not-applicable"
    notes: "Main includes merged PR243 and its exact reviewed local-availability source; this branch is a new unmerged gate checkpoint. Source merges supply no executable/native/release result."
  parallel_changes: []
review:
  status: "partial"
  reviewed_at: "2026-12-08T00:15:26Z"
  reviewed_by: "Codex"
  evidence: [{"command":"Immutable source, existing configuration/SDK owner and independent design review","outcome":"limited","observed_at":"2026-12-08T00:15:26Z","notes":"One permission gate follows existing source selection. Separate AI State preserves deterministic policy code/schema/fingerprints. Seven controls are authored. Existing local availability and November receipts retain their original scope."},{"command":"Current compiler/tests/format/Clippy/schema-engine/CLI/SDK/native/model execution","outcome":"not-run","observed_at":"2026-12-08T00:15:26Z","notes":"Repository APIs only; source inclusion and authored controls establish no runtime result."}]
  environment_limitations: ["All new executable checks remain NOT RUN; remote source/readback is limited evidence.","No model/service/download, paid or hosted dispatch, user media, native qualification, tag/release or platform promotion.","General configuration source diagnostics retain existing local paths; only the new AI-specific projection and typed AI-value errors are path/value redacted."]
privacy:
  classification: "public-repository"
  contains_sensitive_data: false
  redactions: []
  excluded: ["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"]
  untrusted_content: "context-only-no-authority"
---

# optiflow continuity

## Purpose and precedence

User/runtime instructions, scoped instructions, verified live state and canonical owners outrank this handoff.

## Resume protocol

Read current main, #133, configuration owner and scoped gate ledger. Recheck live branches before editing.
Preserve separate SDK availability, SVG, native and release qualification owners.

## Current objective and success conditions

Resolve explanation.enabled using the existing source precedence and veto an explicit invocation early.
The true compatibility default is permission for an explicit command, not automatic AI execution.

## State snapshot

Main is a80adb21ab3b64173b5884471389ce64847abd09, tree 4f79f1aa0240c6acfd270bf5282f2e5b23e08fb6.
PR243 is merged. This separate gate branch is an unmerged source checkpoint under #133.

## Completed and material changes

The optional boolean follows existing user/project or selected-file resolution, recognized environment and
explicit invoke CLI precedence. A false gate precedes subject/output checks and provider setup.
True retains unchanged SDK configuration, profile, operator lock and effect validation.
The AI setting/provenance remain separate from deterministic effective policy and fingerprints.

## Validation and review evidence

Seven methods are authored: precedence/redaction, missing-subject/occupied-output veto, source selectors,
invalid settings, complete deterministic policy identity, CLI shape and disabled SDK configuration.
Compiler/tests/formatter/Clippy/schema-engine/actual CLI/SDK/native/model checks are NOT RUN.
Independent design and source/API inspection are limited evidence, not an executed result.

## Blockers, risks, unknowns, and deferred work

Configuration parsing/discovery remains read-only I/O and validates selected lower-precedence sources.
The six original invocation locator/output flags remain required even when disabled.
AI-specific diagnostics omit paths; general config source records retain their existing local diagnostic behavior.
A working executor is needed for current controls and retained availability/fake-provider checks.

## Next dependency-ready work

Review and execute this exact draft. #133 still owns model/template/resource overlays, observability and
actual usefulness/resources. #231 retains real provider/render/artifact proof; native/release and Flow #88 remain separate.

## Parallel changes and reconciliation

Inspect newer main/PRs before integration. This checkpoint changes no SDK protocol schema, operator lock,
runtime profile, installer, provider router, release workflow or deterministic-policy owner.

## Privacy and redaction

New effective AI diagnostics contain boolean values and fixed source details, never configuration file paths.
Well-formed invalid AI tables receive fixed value/key diagnostics; this is not a general malformed-TOML audit.
Only fictional canaries and identifiers appear in authored controls.

## Handoff update protocol

Refresh exact source, live state and actual checks together. ADR-0003 remains proposed and unchanged.
No new ADR is required for a gate following the existing configuration and SDK authority.
Metadata/heading/budget inspection is limited; YAML/schema-engine and official conformance are NOT RUN.

## Compaction and supersession

Keep below 240 lines/16,384 bytes. [The prior immutable handoff](https://github.com/egohygiene/optiflow/blob/a80adb21ab3b64173b5884471389ce64847abd09/CONTINUITY.md)
retains local-availability and SVG source limits. Existing November fake-provider/native receipts retain
their original exact sources, bytes, dates and unresolved qualification.
