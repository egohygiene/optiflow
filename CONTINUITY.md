---
schema_version: "aether.repository-continuity/v1"
repository:
  id: "egohygiene/optiflow"
  visibility: "public"
  default_branch: "main"
  continuity_path: "CONTINUITY.md"
document:
  status: "active"
  updated_at: "2026-12-07T23:43:59Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: "Hand off distinct bounded local-explanation availability results without changing SDK protocols or provider authority."
  includes: ["Ollama-only typed reasons, existing SDK/CLI mapping, authored synthetic request-path controls and pending executable proof."]
  excludes: ["Generic-provider changes, model downloads/calls, telemetry/configuration completion, native/release qualification and historical receipt rewriting."]
  precedence: ["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"]
  canonical_sources: ["docs/evidence-explanations.md","docs/work/133/LOCAL-AVAILABILITY-2026-12-07.md","src/explanation/ollama/availability.rs","src/explanation/ollama/mod.rs","src/explanation/runtime.rs","src/app/explanation_commands.rs","https://github.com/egohygiene/optiflow/issues/133","docs/work/231/VALIDATION.md"]
work:
  objective: "Preserve bounded redacted local availability while retaining existing process, validation and no-fallback boundaries."
  success_conditions: ["Only the v2 local-wrapper contract routes recognized code/outcome/message pairs after SDK validation.","No failed local candidate or advisory is published; generation uncertainty stays explicit.","Execute new controls and retained SDK/fake-provider checks before acceptance."]
  active_issue:
    provider: "github"
    id: "egohygiene/optiflow#133"
    url: "https://github.com/egohygiene/optiflow/issues/133"
  next:
    kind: "action"
    id: "optiflow-133-review-and-execute-local-availability"
    description: "Review and compile the bounded local-availability checkpoint; run synthetic SDK/HTTP/CLI and retained fake-provider controls, repair observed failures."
    readiness: "blocked"
    references: ["https://github.com/egohygiene/optiflow/issues/133","docs/work/133/LOCAL-AVAILABILITY-2026-12-07.md"]
    depends_on: ["working-executor"]
state:
  base:
    revision: "61f23ddf19f79aeb76b848462e7cead9e292ea85"
    ref: "61f23ddf19f79aeb76b848462e7cead9e292ea85"
    verified_at: "2026-12-07T23:43:59Z"
  candidate:
    branch: "codex/133-local-availability-20261207"
    revision: null
    pull_request:
      provider: "github"
      id: "egohygiene/optiflow#243"
      url: "https://github.com/egohygiene/optiflow/pull/243"
    handoff_state: "in-progress"
  live:
    status: "verified"
    observed_at: "2026-12-07T23:43:59Z"
    default_branch_revision: "61f23ddf19f79aeb76b848462e7cead9e292ea85"
    issue_state: "open"
    pull_request_state: "draft"
    notes: "Main contains merged SVG PR242; draft PR243 is an unmerged local-availability checkpoint. No executable/native/release result is added."
  parallel_changes: []
review:
  status: "partial"
  reviewed_at: "2026-12-07T23:43:59Z"
  reviewed_by: "Codex"
  evidence: [{"command":"Immutable source, existing SDK outcome/validation and independent design review","outcome":"limited","observed_at":"2026-12-07T23:43:59Z","notes":"Private typed reasons reuse existing SDK outcomes and preserve invoke/generic-provider behavior. SDK unsuccessful effects must remain empty; this is not proof of zero network activity. Six controls are authored."},{"command":"Current compiler/tests/format/Clippy/schema-engine/native/model/CLI execution","outcome":"not-run","observed_at":"2026-12-07T23:43:59Z","notes":"This checkpoint is prepared through repository APIs only; no execution authority or result is inferred."}]
  environment_limitations: ["All new executable checks remain NOT RUN; source/readback is limited evidence.","No actual model/service/download, paid or hosted dispatch, source mutation, tag/release or platform promotion.","Existing fake-provider evidence and SVG source controls retain their original exact source and pending limits."]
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

Read current main, #133, the local availability ledger and the existing SDK result owner before editing.
Recheck PR/head state; preserve separate native/release and SVG qualification work.

## Current objective and success conditions

Keep distinct local service/model failures bounded and redacted through existing SDK and CLI owners.
Do not turn failure classifications into permission to retry, substitute models or infer no generation.

## State snapshot

Base main is 61f23ddf19f79aeb76b848462e7cead9e292ea85, tree 98814da7169d87d0862603512252581f2b1e3780.
It includes SVG PR242. The local availability branch is an unmerged checkpoint under #133.

## Completed and material changes

Private typed reasons distinguish missing service/model, changed version/digest, invalid protocol/response,
deadline and cancellation. Existing SDK outcomes and public invoke signature remain unchanged.
Only the v2 local-wrapper contract's validated allowlisted diagnostic pair maps to an existing CLI envelope.
Fixed mode/argv and the trusted operator lock do not attest executable authenticity or provider-reported truth.
Generic v1 process providers and prior fake-provider receipts are untouched.

## Validation and review evidence

Six new methods are authored, including independent synthetic HTTP path observations and status-forgery controls.
Compiler/tests/format/Clippy/schema-engine/native/model/actual CLI checks are NOT RUN.
Remote source/API, independent design and exact181430e peer inspection found no definite blocker; these are
limited evidence. Failed connections now recheck deadline/cancellation before availability classification.
The actual SDK-process-to-CLI journey remains NOT RUN; no runtime result is claimed.

## Blockers, risks, unknowns, and deferred work

SDK unsuccessful results require empty contributions/effects, which does not establish zero network/chat activity.
Post-generation refusal can follow an accepted request. No automatic retry is added.
A working executor is needed for these controls and retained SDK/fake-provider checks.

## Next dependency-ready work

Review this exact draft, execute focused checks and repair observed failures. #133 still owns configuration,
observability and real-model usefulness/resource qualification. #231 retains actual provider/render/artifact proof.
Native/release and final-suite #88 acceptance remain separate.

## Parallel changes and reconciliation

Inspect newer main and open PRs before integration. Preserve SVG source, PNG/video schemas and native gates.
This checkpoint changes no SDK protocol schema, installer, router, model choice or release workflow.

## Privacy and redaction

Public code/messages use fixed bounded reasons. Raw service bodies, deployment locators and OS errors stay
out of these new portable diagnostics; this is not a general audit of historical generic-provider messages.

## Handoff update protocol

Update exact source, live state and real check results together. ADR-0003 remains proposed and unchanged.
No new ADR is required for internal typed diagnostics within the existing local-wrapper boundary.
Metadata/heading/budget inspection is limited; YAML/schema-engine and official conformance are NOT RUN.

## Compaction and supersession

Keep below 240 lines/16,384 bytes. [The prior immutable handoff](https://github.com/egohygiene/optiflow/blob/61f23ddf19f79aeb76b848462e7cead9e292ea85/CONTINUITY.md)
preserves the earlier SVG checkpoint, 16 authored controls and manually assembled lock limitations.
November fake-provider/qualification receipts retain their original bytes, exact sources and uncertainty.
