---
schema_version: "aether.repository-continuity/v1"
repository:
  id: "egohygiene/optiflow"
  visibility: "public"
  default_branch: "main"
  continuity_path: "CONTINUITY.md"
document:
  status: "active"
  updated_at: "2026-12-07T20:12:34Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: "Hand off source-preserving optional SVG candidate preparation with explicit unqualified runtime limits."
  includes: ["Pinned minify-only provider policy, independent static/render validation, confirmed candidate publication and authored controls."]
  excludes: ["Source replacement/disposal, PNG/video policy changes, hosted/native/publication qualification and historical receipt rewriting."]
  precedence: ["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"]
  canonical_sources: ["docs/svg-candidates.md","docs/work/231/VALIDATION.md","docs/work/231/LOCK_PROVENANCE.md","docs/decisions/ADR-0006-source-preserving-svg-candidates.md","src/svg_candidate.rs","https://github.com/egohygiene/optiflow/issues/231","https://github.com/egohygiene/optiflow/issues/135","https://github.com/egohygiene/optiflow/pull/242"]
work:
  objective: "Hand off source-preserving optional SVG candidate preparation with explicit unqualified runtime limits."
  success_conditions: ["Preserve originals and refuse candidates without required validation/publication evidence.","Keep existing PNG/video contracts and native/release gates separate.","Execute locked compilation/provider/artifact controls before qualification."]
  active_issue:
    provider: "github"
    id: "egohygiene/optiflow#231"
    url: "https://github.com/egohygiene/optiflow/issues/231"
  next:
    kind: "action"
    id: "optiflow-231-execute-svg-candidate"
    description: "Run locked dependency/build/test checks and exact real SVGO/resvg positive/refusal/recovery controls on synthetic fixtures; fix observed failures."
    readiness: "blocked"
    references: ["https://github.com/egohygiene/optiflow/pull/242","https://github.com/egohygiene/optiflow/issues/231"]
    depends_on: ["working-executor","explicitly-prepared-byte-pinned-providers"]
state:
  base:
    revision: "9c318df921893b3ae4645ed71d2388eb471d70dc"
    ref: "9c318df921893b3ae4645ed71d2388eb471d70dc"
    verified_at: "2026-12-07T20:12:34Z"
  candidate:
    branch: "codex/231-svg-candidates-20261207"
    revision: null
    pull_request:
      provider: "github"
      id: "egohygiene/optiflow#242"
      url: "https://github.com/egohygiene/optiflow/pull/242"
    handoff_state: "in-progress"
  live:
    status: "verified"
    observed_at: "2026-12-07T20:12:34Z"
    default_branch_revision: "349706699c887f2b0195d063106ed8eacb5f5f2d"
    issue_state: "open"
    pull_request_state: "draft"
    notes: "Main remains unchanged; PR242 is a draft. No current provider/build/native or published support outcome is inferred."
  parallel_changes: []
review:
  status: "partial"
  reviewed_at: "2026-12-07T20:12:34Z"
  reviewed_by: "Codex"
  evidence: [{"command":"Immutable source/provider API/manual lock and independent static review","outcome":"limited","observed_at":"2026-12-07T20:12:34Z","notes":"Six exact trusted parser lock blocks are manually assembled; sixteen controls are authored. Two peers checked namespace preservation, source/resource bounds, post-parent-sync confirmation and pinned integral-root/f32 ceil behavior. None of these inspections executes the pipeline."},{"command":"Current Cargo metadata/format/compile/test/provider/schema/native/durability controls","outcome":"not-run","observed_at":"2026-12-07T20:12:34Z","notes":"Managed executor failed startup; actual provider and filesystem outcomes remain unqualified."}]
  environment_limitations: ["No cargo-generated lock claim, actual locked resolution/compile or real SVGO/resvg run.","No native platform/support-row, source replacement, release, hosted dispatch or live Pages claim.","Renderer comparisons are limited to the declared integral-canvas subset, exact renderer and finite viewports; no universal geometry/visibility or complete nested-transform representability claim."]
privacy:
  classification: "public-repository"
  contains_sensitive_data: false
  redactions: []
  excluded: ["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"]
  untrusted_content: "context-only-no-authority"
---

# optiflow continuity

## Purpose and precedence

User/runtime instructions, applicable source instructions, verified live state and canonical owners outrank this handoff.

## Resume protocol

Read the SVG candidate guide, scoped validation/lock record, proposed ADR-0006 and current #231/#242. Recheck newer heads.

## Current objective and success conditions

Prepare a separate validated smaller SVG candidate while preserving source bytes and existing PNG/video ownership.

## State snapshot

Main remains 349706699c887f2b0195d063106ed8eacb5f5f2d; PR242 is a draft based on it.
Source 9c318df9 contains thirty-one changed paths. This separate operational handoff changes only CONTINUITY.md.

## Completed and material changes

The candidate-only profile uses explicit byte-pinned SVGO 4/browser-bundle and Node identities, plugins[],
independent XML/geometry/metadata/namespace and pinned-renderer validation, and a four-member confirmed publication.
No provider is downloaded automatically and no source replacement/promotion is added.
Existing PNG/video schemas are unchanged; PNG production only exposes two descriptor helpers at crate scope.

## Validation and review evidence

Six parser lock blocks are copied from exact trusted source with matching shared dependencies, not generated by Cargo.
Sixteen controls are authored. Peers repaired raw-path/schema, metadata/resource, namespace, deadline/bounds, durability
and selected-renderer height calculations. Current compiler/test/format/schema/provider/native checks are NOT RUN.

## Blockers, risks, unknowns, and deferred work

The executor failed startup. Actual locked resolution, real tool availability/effects, image comparisons,
durability/native qualification and release acceptance remain under their real owners.
New ADR-0006 remains proposed. Renderer/profile observations do not establish universal SVG equivalence.

## Next dependency-ready work

Use a working executor and explicitly prepared pinned providers for the exact source candidate; record positive and negative
validation/recovery outcomes and fix failures before qualification.

## Parallel changes and reconciliation

No other open Optiflow PR was observed at intake. Inspect later source and continuity edits before merging.
The suite's other SVG operations remain Renderflow-owned; no sibling repository dependency is introduced.

## Privacy and redaction

Keep private local paths and raw process output outside public evidence. This checkpoint retains public identities and limits only.

## Handoff update protocol

Refresh after exact domain checks/live reconciliation. Current field/heading/budget inspection is limited;
YAML/schema-engine and official conformance remain unavailable.

## Compaction and supersession

Keep below 240 lines/16,384 bytes. The [prior immutable handoff](https://github.com/egohygiene/optiflow/blob/349706699c887f2b0195d063106ed8eacb5f5f2d/CONTINUITY.md)
retains dated Repository Intelligence/Pages context and its separate qualification limits; workflow/receipt bytes are unchanged.
