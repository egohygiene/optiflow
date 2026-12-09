---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/optiflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-09T00:01:58Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off setup-only numeric generation overlays through the existing explanation configuration and immutable SDK setup owners.","includes":["Required limits, explicit input precedence, legacy request/report compatibility and limited source evidence."],"excludes":["Live invocation overrides, model/template/socket overlays, model or native qualification, shared frameworks and release authority."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AI_CONSTITUTION.md","src/configuration/explanation.rs","src/configuration/explanation/setup.rs","src/configuration/resolver.rs","src/explanation/ollama/setup.rs","src/explanation/runtime.rs","schemas/local-explanation-setup-selection-v1.schema.json","docs/configuration.md","docs/evidence-explanations.md","docs/work/133/SETUP-LIMITS-20261208.md","docs/decisions/ADR-0003-evidence-explanations.md","https://github.com/egohygiene/optiflow/issues/133","https://github.com/egohygiene/flow/issues/88"]}
work: {"objective":"Resolve explicitly selected context/output limits only while generating a fresh local explanation setup, keeping native SDK-lock invocation exact.","success_conditions":["Legacy complete v1 request values and absent serialized state retain their meaning and bytes.","Optional selection inherits only omitted numeric leaves; explicit setup CLI flags win; missing or invalid final limits refuse before writes.","The existing setup writer owns immutable request/profile/configuration/manifest/lock bytes and no current configuration amends a saved lock.","No source policy, enabled authority, model choice, runtime, provider, download or qualification is silently added."],"active_issue":{"provider":"github","id":"egohygiene/optiflow#133","url":"https://github.com/egohygiene/optiflow/issues/133"},"next":{"kind":"action","id":"review-setup-limits-and-execute-scoped-controls","description":"Review this bounded source draft, then execute the authored resolver/CLI/SDK-lock controls on a working executor before platform/model/release claims.","readiness":"ready","references":["https://github.com/egohygiene/optiflow/issues/133","https://github.com/egohygiene/flow/issues/88","docs/work/133/SETUP-LIMITS-20261208.md"],"depends_on":[]}}
state: {"base":{"revision":"b0f5376866d38142ef441d87956fad0970fa8e33","ref":"main","verified_at":"2026-12-09T00:01:58Z"},"candidate":{"branch":"codex/133-explanation-setup-limits-20261208","revision":null,"pull_request":null,"handoff_state":"ready-for-review"},"live":{"status":"verified","observed_at":"2026-12-09T00:01:58Z","default_branch_revision":"b0f5376866d38142ef441d87956fad0970fa8e33","issue_state":"open","pull_request_state":"not-applicable","notes":"Fresh provider main/issue/open-PR reads confirm the immutable base and open owning issue; no Optiflow PR is open at observation. This candidate has not been merged, executed or released. The stale prior identity/navigation handoff is retained in immutable base history."},"parallel_changes":[]}
review: {"status":"partial","reviewed_at":"2026-12-09T00:01:58Z","reviewed_by":"Codex","evidence":[{"command":"GitHub immutable source/diff and actual setup/profile/operator-lock inspection","outcome":"limited","observed_at":"2026-12-09T00:01:58Z","notes":"Root and a peer inspected functional71bece3 with no definite blocker. Existing owner/runtime and complete request/report schemas remain unchanged; no compiled proof."},{"command":"Remote V8 JSON/local-reference and schema registration inspection","outcome":"limited","observed_at":"2026-12-09T00:01:58Z","notes":"Both touched schemas parse, have canonical IDs, no external refs and closed optional numeric shapes; the new selection is in Contract/schema dispatch. This is not a schema engine."},{"command":"Authored eight pure selection, four CLI/configuration and one setup/SDK-lock controls","outcome":"not-run","observed_at":"2026-12-09T00:01:58Z","notes":"Thirteen new test methods are source only. Inert synthetic fixtures do not establish real process/model/native evidence."},{"command":"cargo test --locked --lib configuration::explanation::setup; cargo test --locked --lib explanation::ollama::tests::setup_limit_resolution; cargo test --locked --test cli_configuration setup_limit; cargo fmt --all -- --check; cargo clippy --locked --all-targets --all-features -- -D warnings; cargo test --locked --all-targets; git diff --check","outcome":"not-run","observed_at":"2026-12-09T00:01:58Z","notes":"Executable qualification is deferred. No workspace, compiler, formatter, schema/continuity engine, native/Mac/provider/model/CLI or CI command was run."}],"environment_limitations":["Only remote source/GitHub metadata and limited JSON/reference inspection occurred; all executable checks remain NOT RUN.","Requested numeric limits and API-reported usage are not independently measured host/memory/token enforcement or actual weight/offline/model-quality proof.","Raw configured source records keep existing local diagnostics; only AI numeric projections omit paths. No new source privacy classification or general sanitizer is claimed.","Previous dated identity/native/fake-provider receipts keep their original exact subjects and clocks. This handoff does not rerun or promote them.","ADR-0003 remains Proposed; its same-boundary amendment is not ratification or a legacy decision/index migration. No publication or mutation authority is added."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

# optiflow continuity

## Purpose and precedence

Current runtime/user instructions, scoped rules, live evidence and canonical
owners outrank this handoff. It records one source proposal, not a roadmap or
permission to invoke a provider, merge or publish.

## Resume protocol

Read AI_CONSTITUTION.md, the setup-limit ledger and actual #133/branch state.
Verify main, candidate and any parallel source independently before writes.

## Current objective and success conditions

Add optional numeric setup context/output selection through the existing
configuration owner. Keep complete v1 requests, current SDK-lock authority,
deterministic policy and no-default behavior exact.

## State snapshot

Immutable base and separately observed main are b0f5376866d38142ef441d87956fad0970fa8e33.
The candidate branch is codex/133-explanation-setup-limits-20261208.
No PR exists at this observation. Candidate revision is null to avoid self-reference.
The prior browser-pack/navigation handoff is preserved at that immutable base;
it describes earlier source, not the present default-branch state.

## Completed and material changes

The pure configuration selection resolves file/environment, explicit document
and setup CLI numeric leaves in that order. A distinct closed selection input
allows omission; a complete legacy request retains both explicit numbers.
Both final limits must exist and obey old bounds/output<context before writes.
Existing setup::write generates exactly its old members and marker from the
resolved complete request. Current invoke never reads or reapplies these settings.
Configuration enabled remains invocation-only and cannot rewrite setup grants.

## Validation and review evidence

Root and an independent peer inspected the functional source.
Thirteen controls are authored; compiler/tests/schema engines/native checks
are NOT RUN. Limited JSON/ref/registration and Git source readback are distinct
from executed conformance. No dependency, Cargo or provider command was used.

## Blockers, risks, unknowns, and deferred work

Actual CLI/SDK execution, pinned Rustfmt/build matrix, native/offline/model
usefulness and full #133/Flow#88 acceptance remain open. No raw-source capability,
new model/template/socket overlay, retry/fallback or OS sandbox is introduced.
Requested generation bounds do not independently measure actual resource use.

## Next dependency-ready work

Review this source draft and run the ledger's scoped controls on a working
executor. Keep real model/host and eventual release evidence separately owned.

## Parallel changes and reconciliation

No open Optiflow PR was observed before this draft. Other suite repositories
own their separate branches. Recheck main/PRs and reconcile shared continuity
by current facts rather than concatenating old prose.

## Privacy and redaction

Only public source facts, fixed control purposes and hashes are retained.
Numeric AI explanations omit paths and protected request/model/socket fields.
The private resolved setup request remains in the existing private bundle.

## Handoff update protocol

Before PR presentation/update, read back all intended paths, compare full
predecessor tree/modes and record the actual draft reference. Official schema
and continuity engines remain unrun; source inspection grants no approval.

## Compaction and supersession

This current handoff replaces stale operational prose. Git and canonical
receipts retain prior identity/native/qualification history without relabeling
its subjects, dates or human dispositions.
