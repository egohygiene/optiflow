---
schema: aether.architecture-document/v1
id: optiflow-roadmap
title: OptiFlow Roadmap
kind: architecture-document
version: 0.1.17
status: draft
owners:
  - egohygiene
created: 2026-08-18
updated: 2026-12-15
governed_by:
  - architecture-roadmap
depends_on:
  - optiflow-vision
  - optiflow-pillars
  - optiflow-architecture
  - optiflow-decisions
related:
  - optiflow-methodology
  - optiflow-meta
supersedes: []
---

> November 6, 2026 #146 source continuation: selected Linux provider-resource
> guard, independent closed-container/full-decode comparison and private
> strictly-smaller stream-copy publication are authored. Native/host qualification,
> full host memory scope, folders and video mutation remain open. No tests/CI/
> provider/media execution occurred. [Handoff](docs/work/146/CANDIDATES.md).


# OptiFlow Roadmap

## Final boss-session owner — December15,2026

The maintainer requested one remaining Flow-suite tracker:
[Flow88](https://github.com/egohygiene/flow/issues/88). This repo's remaining open tracker scope transfers there for
independent source closeout, later hands-on checks/decisions, audit/repairs and
qualified release readiness. See the immutable [full issue/comment intake](https://github.com/egohygiene/flow/blob/cdd01b9b4f3afc065c2f68ae8c13b552f6ac62a8/docs/work/88/source-intake-20261215/README.md)
and [boss-session guide](https://github.com/egohygiene/flow/blob/cdd01b9b4f3afc065c2f68ae8c13b552f6ac62a8/docs/work/88/BOSS-SESSION-20261215.md).

Closing a superseded tracker changes ownership, not implementation or acceptance.
Every original body/comment/predecessor criterion, genuine human decision,
known failure, provider/release/consumer dependency and current execution
deferral remains active under the final owner. Unfinished implementation stays
a blocker. No compiler/tests/native/model/host/CI/install/release ran, and no
green support matrix or working Homebrew installation is inferred.
Earlier dated issue navigation below remains historical source context.


## 2026-10-28 video pipe limits and operation budget checkpoint

The [#146 resource checkpoint](docs/video-resource-bounds.md) builds on draft
[PR #149](https://github.com/egohygiene/optiflow/pull/149). The video adapter now
uses opt-in nonblocking Linux/macOS pipe capture: first detected output overflow
aborts capture, stdin is borrowed without a second full copy, and the child
group is cleaned before its leader is reaped. A shared cooperative deadline
covers the whole observation instead of resetting time for each provider call.

Memory, total scratch and escaped-process containment remain unenforced. This
is not the full RequestedLimits coordinator, a usable optimizer or a qualified
native result. Code/tests remain unrun; builds, lint, schema/corpus/drift checks,
provider/media execution and CI remain deferred. See the
[handoff](docs/work/146/RESOURCES.md). Earlier receipts below retain their
historical status; no existing PR was merged by this continuation.

## 2026-10-28 video provider observation checkpoint

The next [#146](https://github.com/egohygiene/optiflow/issues/146) checkpoint
builds on draft [PR #148](https://github.com/egohygiene/optiflow/pull/148).
It adds [source/provider observation](docs/video-provider-observation.md), a
strict parser for the pinned provider's reported FFV1 subset, and an internal
untrusted encoder-capture primitive using the same recipe as the planner.
This source has not been built or executed. It exposes a development
observation example, not an optimizer CLI or accepted video artifact.

The runner's memory/scratch/process-tree enforcement and FFprobe's incomplete
feature/decode coverage are explicit gaps. The full candidate workflow stays
unavailable until those boundaries, independent output validation and video
publication are implemented and qualified. No test, build, lint, schema/drift,
native/provider/media or CI execution is claimed. The
[handoff](docs/work/146/OBSERVATION.md) records continuation; all previous
issue scopes and dated receipts below are preserved.

## 2026-10-28 video candidate planning checkpoint

The #136 source repair merged through
[PR #147](https://github.com/egohygiene/optiflow/pull/147) at
`e8c70b381a072dbcb55f0c2930d01c5c507d4aa7`; its execution acceptance remains
open. [#146](https://github.com/egohygiene/optiflow/issues/146) now begins with
a [typed video request and FFmpeg recipe](docs/video-candidate-planning.md),
an explicitly selected remux/lossy policy, and a synthetic input recipe. This
prepares supplied declarations for review only. It executes no provider,
produces no optimized file and exposes no new product command.

The next producer checkpoint needs richer host observations, enforceable
resource limits, independent byte/timing validation and versioned video
candidate publication. Folder traversal and qualified replacement/disposal
follow. [Flow #70](https://github.com/egohygiene/flow/issues/70) tracks explicit
before/after composition through compatible released artifacts. PNG
#95/#121, native #111/#93 and corpus #65 retain their existing scope. All
testing, builds, lint, corpus/schema checks, native/media execution and CI are
deferred. The [handoff](docs/work/146/HANDOFF.md) records the source and limits.

## 2026-10-28 corpus repair and video-folder path

The live issue ledger is [#135](https://github.com/egohygiene/optiflow/issues/135).
This checkpoint authors [#136](https://github.com/egohygiene/optiflow/issues/136)'s
dependency-only corpus binding repair against main
`1fc964fd931f0a6bb4e47a45cbf085a9d57b1c80`. It retains the existing lockfile,
changes only its recorded digest in the fixture index, and adds an explicit
lock-only authoring helper. The [handoff](docs/work/136/HANDOFF.md) records
dependency review scope and deferred qualification. Tests, corpus checks,
lint and CI remain unrun; #136 stays open. #137's test-root correction is
already on main but still awaits native qualification. #111 remains in draft
[PR #122](https://github.com/egohygiene/optiflow/pull/122); #65 and #93 retain
their corpus and native/release work.

The user's folder-of-videos goal now has a separate implementation issue:
[#146](https://github.com/egohygiene/optiflow/issues/146). Start with a small
source-preserving video candidate trial and synthetic inputs, then bounded
recursive candidate processing. Distinguish remuxing from explicitly selected
lossy encoding; neither promises a size reduction on every input. Qualified
replacement, recovery and explicit original disposal follow through the
existing transaction engine. This candidate work can begin independently of
PNG replacement; [#95](https://github.com/egohygiene/optiflow/issues/95) and
PNG-first [#121](https://github.com/egohygiene/optiflow/issues/121) keep their
scope. Current exact deduplication identifies identical video copies; current
Optiflow does not yet recompress distinct videos. This is an implementation
path, not a claim that video replacement is ready.

Earlier dated handoffs and execution snapshots below are historical. The
longer-horizon audio/video scope remains under the `v0.5.0` section.

## 2026-10-06 UTC standalone Mac property-contract checkpoint

Draft [PR #122](https://github.com/egohygiene/optiflow/pull/122) adds an
application-owned [cross-copy property declaration contract](docs/execution-macos-copy-properties.md).
The host-neutral library reviews explicit ACL state, ordered entries, bounded
xattrs, ownership, mode and exact timestamps, then computes a fingerprint bound
to its new schema/profile. It neither observes nor mutates files; no old
fingerprint or execution v1–v4 format is reinterpreted. The schema, synthetic
example and focused tests are authored, with all executable checks deferred.

This finishes a bounded representation prerequisite, not the native ACL gate.
The next functional work remains backend qualification/adoption, fresh native
observations and discriminated journal integration before Mac cross-volume
copy/restore, finalization and #111's native qualification. #93 still owns the
release; #95 and #121 remain downstream. The
[handoff](docs/work/111/HANDOFF.md) owns the exact checkpoint and remaining work.

## 2026-10-06 UTC ACL adapter failure-boundary checkpoint

Draft [PR #122](https://github.com/egohygiene/optiflow/pull/122) extends the
proposed dependency with a private native-call transport and authored failure
cases for denied/unsupported observations, setter errors and failed or unequal
read-back. Additional native cases cover property preservation and inherited
destination ACL replacement. These cases remain unrun; the adapter is still
an inert proposal. Native qualification and dependency adoption must precede
Mac cross-volume integration and retained-copy finalization. See the
[adapter packet](docs/work/111/acl-adapter/README.md) for the remaining matrix.

## 2026-10-06 UTC descriptor ACL dependency proposal

Draft [PR #122](https://github.com/egohygiene/optiflow/pull/122) now contains a
[pinned exacl extension patch and adoption packet](docs/work/111/acl-adapter/README.md)
for bounded, lossless descriptor-based Darwin ACL copying and verification.
This is concrete dependency proposal source, not an adopted library or enabled
Mac cross-volume path. Native validation, dependency acceptance and Optiflow
evidence/copy integration remain outstanding. No checks, upstream submission,
merge or release occurred. The [handoff](docs/work/111/HANDOFF.md) owns the
remaining sequence.

## 2026-10-06 cross-volume prerequisite and recovery hardening

Draft [PR #122](https://github.com/egohygiene/optiflow/pull/122) continues #111
with explicit whole-plan Mac refusal coverage and recovery identity checks.
The cross-volume investigation identified a missing safe descriptor-bound
Darwin ACL backend. The [proposed adapter contract](docs/work/111/MACOS_CROSS_VOLUME.md)
specifies preservation, independent verification, bounds and evidence compatibility.
Cross-volume Mac mutation remains unsupported; this checkpoint does not claim
that a copy path has been implemented. The same-volume draft still needs all
deferred checks. See the [handoff](docs/work/111/HANDOFF.md) for the finite sequence.

## 2026-10-05 macOS/APFS first checkpoint

The current candidate starts from `c5dbcd1761e810aea228389b8ba017acc97a411e`.
PR #113, including the stacked #114 implementation, and Dependabot PRs
#116–#120 are merged. #112 and #94 are closed; PNG candidate production is
development source, with real OxiPNG and native qualification still outstanding.

[#111](https://github.com/egohygiene/optiflow/issues/111) now has a bounded
same-volume macOS/APFS implementation checkpoint: quarantine, operator resume,
collision-safe restore, and verified empty-namespace cleanup. It is **unvalidated
draft work**, not a release or completed macOS port. Cross-volume plans and
finalization remain refused on macOS. No checks or CI were run for this candidate.

The [durable handoff](docs/work/111/HANDOFF.md) owns the remaining finite sequence:
validate this boundary, implement cross-volume/property preservation and
finalization parity, then complete native disposable-volume qualification before
#93's release work. #95 remains gated on #93. The signed v0.1.1 is unchanged and
read-only. Earlier dated handoffs below are historical snapshots.

## 2026-09-28 source-preserving PNG candidate review handoff

[#94](https://github.com/egohygiene/optiflow/issues/94) builds on the
synthetic PNG/provider fixtures in [#112](https://github.com/egohygiene/optiflow/issues/112).
Its [review PR #114](https://github.com/egohygiene/optiflow/pull/114) is
stacked on the [#112 fixture PR #113](https://github.com/egohygiene/optiflow/pull/113)
until that branch merges. It adds an explicitly selected OxiPNG v10.2.1 producer, independent
bounded byte validation, separate candidate evidence/artifact-set v1 schemas,
private no-replace publication and read-only status/recovery for interrupted
candidate staging. [The candidate protocol](docs/png-candidate-production.md)
records the exact subset and remaining resource limits. The source is not
replaced, moved, or deleted. [Local synthetic validation](docs/validation/optiflow-94-local.json)
passed; native macOS, real OxiPNG and hosted CI remain unverified. The #65 umbrella still owns broader fixture
families; #111 and #93 remain the native mutation/release qualification gate;
#95 may only join after #93 and #94 are reviewed and merged. The signed v0.1.1
release remains read-only. The #112 snapshot below describes an earlier
checkpoint.

## 2026-09-28 PNG corpus review handoff

The #93 release qualification remains open after PR #110 merged at
`67439404c5b98da72d48d50c08c826dc99d0678c`; #111 owns the native
macOS/APFS mutation port needed before that release. The signed, read-only
`v0.1.1` is still the latest public OptiFlow release.

[#112](https://github.com/egohygiene/optiflow/issues/112) is the bounded
PNG/provider/candidate fixture tranche of the open
[#65](https://github.com/egohygiene/optiflow/issues/65) corpus umbrella. This
branch adds synthetic, deterministic, drift-checked evidence for the
read-only PNG byte validator and candidate-contract checker. It does not
execute OxiPNG, publish a candidate artifact, or authorize source mutation.
Review its [local validation](docs/validation/optiflow-112-local.json) and PR
before using these fixtures as the starting point for
[#94](https://github.com/egohygiene/optiflow/issues/94). #94 must
still prove the real bounded provider and candidate publication paths.
The broader #65 media, perceptual, compatibility, and stress families remain
open; #95 still joins #93 and #94.

## 2026-09-27 mutation release qualification handoff

#96 merged through PR #109 at `8f1f96044ac24efbc230eee0dd6dde03fa5eab2b`.
#93 is the next release gate. Current development mutation and recovery are
Linux-only; no APFS/removable-volume or native macOS mutation proof exists.
The read-only `v0.1.1` remains the latest public release. The signed release
path rejects all new source/version pairs until distinct native mutation pilot
receipts, target install/upgrade evidence and release review exist. The
[disposable-volume procedure](docs/external-drive-mutation-pilot.md) records
the needed proof and its limits; #94 stays separate after relevant #65 fixtures.

## 2026-09-27 finalization review handoff

PR review for #96 follows the merged #92 recovery work at
`e50c3b206a243ce607d6863cca8b2423711cde2a`. This branch adds only
explicit retained-copy finalization under a separate v4 authorization and
append-only journal. The immutable v0.1.1 release remains read-only. Review
the [protocol](docs/execution-finalization.md),
[synthetic validation receipt](docs/validation/optiflow-96-local.json),
and PR before merging; the next dependency is #93. #94 still depends on the
relevant #65 fixture work. The earlier #92 handoff below is historical.

## 2026-09-27 recovery review handoff

The immutable, independently verified `v0.1.1` remains read-only. #90 and
#91 are complete on `main`; the #106 CI maintenance work also merged through
PR #107 at `85e8208c1105f591166ba7b4c5e40fd9dac09b05`. This branch
implements #92's Linux-only operator recovery over new v3-bound mutation
runs; review its synthetic local validation and PR before merging. Historical
v2 mutation rows stay inspection-only. After #92 review and merge, re-query
live dependencies and take #96, then #93. #94 additionally needs relevant
#65 fixture work before #95. The 2026-09-26 snapshot below is historical.

## 2026-09-26 live suite handoff

> [!IMPORTANT]
> This is the current agent handoff for Optiflow's contribution to the Flow
> suite. The operator-ready execution chain below remains authoritative for
> product work; this section adds the cross-repository convergence points.

### Immediate Optiflow chain

```text
#88
 ↓
#89 ─────────────────────────────→ Flow #50 read-only adapter
 ↓
#90
 ↓
#91
 ↓
#92
 ↓
#96
 ↓
#93 ─────────────────────────────→ Flow #50 mutation-capable extension

#65 relevant fixtures → #94
                    #93 + #94 → #95
```

1. [#88](https://github.com/egohygiene/optiflow/issues/88) supplies the
   [filesystem corpus](docs/filesystem-corpus.md): 17 deterministic filesystem,
   path, state, and removable-volume recipes, with bounded PR/scheduled tiers
   and no mutation authority. Completed through PR #101, merged at `ddc4b01`.
2. [#89](https://github.com/egohygiene/optiflow/issues/89) delivered the
   immutable read-only external-drive `v0.1.1` pilot from `b82599a`.
   All three native targets qualified, the signed bundle was published, and
   [independent verification](docs/validation/optiflow-v0.1.1-release.json)
   passed. The [operator guide](docs/external-drive-pilot.md) explains its
   boundaries. This release is sufficient for the first read-only
   [Flow #50](https://github.com/egohygiene/flow/issues/50) integration work.
3. [#90](https://github.com/egohygiene/optiflow/issues/90) through
   [#93](https://github.com/egohygiene/optiflow/issues/93), in the order
   #90 → #91 → #92 → #96 → #93, earn bounded transactional authority and
   publish the exact-deduplication `v0.2.0` release. Flow must not infer this
   authority from the earlier read-only release.
4. [#94](https://github.com/egohygiene/optiflow/issues/94) may proceed after the
   relevant fixture families under
   [#65](https://github.com/egohygiene/optiflow/issues/65) are ready. It
   produces source-preserving OxiPNG candidates only.
5. [#95](https://github.com/egohygiene/optiflow/issues/95) joins #93 and #94 to
   reuse the proven transaction engine for independently validated lossless PNG
   replacement.

[#60](https://github.com/egohygiene/optiflow/issues/60) remains gated on the
shared ADR system and is outside this product critical path.
[#61](https://github.com/egohygiene/optiflow/issues/61) remains the
post-roadmap repository/backlog/Identity audit and should run after the active
product/release lane, before the final suite-level Flow audit.

<!-- BEGIN ROADMAP EXECUTION SNAPSHOT -->
<!-- roadmap-manifest
schema: hygiene.roadmap/v1alpha1
repository: egohygiene/optiflow
visibility: public
publication: composed
route: /roadmap/
updated: 2026-09-26
-->
## 2026-09-26 execution snapshot

> This evidence-reconciled snapshot is the issue-generation and visual-roadmap handoff. The longer-horizon strategy below remains canonical context; generated HTML, JSON, progress, issue plans, and commit lists are projections.

**Lifecycle:** released and verified read-only `v0.1.1`; development source adds
approved execution previews and Linux-only bounded quarantine

**Current gate:** #88, #89 and #90 are complete. #90 merged through PR #104
as `437fc326c37fd91b4c9f84a67efd097a17c6f0c6`. #91 implements the
first narrow Linux-only source mutation in development source; #92 owns
status, idempotent resume and restore after #91 review/merge.

**Validation handoff:** Review focused local corpus evidence and the PR without
waiting on hosted CI. The operator will handle the broader CI/lint sweep;
hosted workflow completion is not a blocking agent polling loop. #65 remains
open for the later media, provider, perceptual, and candidate families.

**North-star outcome:** A trustworthy optimization protocol that begins read-only, binds observations to native handles, and advances to reviewed transactions.

### Visual roadmap publication

**Mode:** `composed`  
**Route:** `/roadmap/`  
**Current publication evidence:** The public `v0.1.1` release targets
`b82599a2231e997d42fd9f26f4b59587f4ae14cf` and includes signed, independently
verified release-bundle evidence and native pilot receipts for all three
targets. [Run 36264382086](https://github.com/egohygiene/optiflow/actions/runs/36264382086)
passed all eight release jobs. This does not assert unrelated hosted CI is
green. Issue #28 completed production site publication and rollback evidence.

Compose dist/roadmap/ into the repository's existing final site artifact at /roadmap/. The current Pages workflow remains the only deployer.

### Quest line

<!-- roadmap-step
id: OPT-Q01
status: complete
depends_on: []
issues: []
-->
#### OPT-Q01 — Complete the read-only protocol

**State:** `complete`

**Depends on:** None

**Outcome:** NativePath, handle-bound observations, and artifact-set protocol provide a strong read-only alpha.

**Exit criteria:**

- [x] Observation identity remains bound to native handles.
- [x] Artifact sets validate deterministically in CI.

**Current evidence:**

- PR #38 merged at 64c7b3f5fc46c0437b83e66be14d0b74ed179079.
- PR #39 merged at 908cc2d3cc25a9a1d928335b6520c92b33d1c061 on 2026-08-21; CI, docs, and site were green.

<!-- roadmap-step
id: OPT-Q02
status: complete
depends_on: [OPT-Q01]
issues: [26]
-->
#### OPT-Q02 — Close v0.1 adversarial gaps

**State:** `complete`

**Depends on:** `OPT-Q01`

**Outcome:** The read-only alpha withstands adversarial inputs.

**Exit criteria:**

- [x] Issue #26 closes with adversarial fixtures.

**Current evidence:**

- Issue #26 closed with the adversarial matrix and retained workflow evidence.

<!-- roadmap-step
id: OPT-Q03
status: complete
depends_on: [OPT-Q02]
issues: [27]
-->
#### OPT-Q03 — Publish a signed v0.1 release

**State:** `complete`

**Depends on:** `OPT-Q02`

**Outcome:** Issue #27 provides immutable, verifiable release artifacts for the read-only protocol.

**Exit criteria:**

- [x] Artifacts are signed or attested with documented verification.
- [x] A tagged release passes clean-room installation and protocol fixtures.

**Current evidence:**

- Issue #27 closed after the `v0.1.0` release and signed-release workflow completed.

<!-- roadmap-step
id: OPT-Q04
status: complete
depends_on: [OPT-Q03]
issues: [29, 51, 66]
-->
#### OPT-Q04 — Add safe extensions, CLI, performance, and media profiles

**State:** `complete`

**Depends on:** `OPT-Q03`

**Outcome:** Issues #51, #29, and #66 add an explicit read-only provider
boundary, make the protocol usable and measurable, and publish the first
versioned media-profile evidence without weakening safety.

**Exit criteria:**

- [x] Issue #51 publishes typed roles, versioned declarations and locks, bounded invocation, deterministic resolution, and adversarial refusal evidence.
- [x] CLI behavior and performance budgets are tested.
- [x] Media profiles retain read-only evidence and stable artifact identity.

**Current evidence:**

- Issue #51 closed through PR #62 with the additive read-only extension SDK;
  flow #7 remains the suite ownership boundary.
- Issue #29 preserves the stable CLI outcome contract, splits scan,
  report/plan, and extension command coordination, and enforces a retained
  synthetic performance baseline without adding mutation authority.
- Issue #66 adds `optiflow.media-profile-evidence.v1` and the built-in
  `optiflow.builtin.lossless-png-review@1.0.0` profile. It emits deterministic,
  provider-bound review opportunities from current PNG observations without
  creating output files or estimating savings.

<!-- roadmap-step
id: OPT-Q05
status: planned
depends_on: [OPT-Q03, OPT-Q04]
issues: [65, 75, 78, 80, 83, 85, 87, 88, 89, 90, 91, 92, 96, 93, 94, 95]
-->
#### OPT-Q05 — Introduce reviewed transactions and stabilize

**State:** `planned`  
**Depends on:** `OPT-Q03`, `OPT-Q04`

**Outcome:** A v0.2 transactional protocol advances through beta to v1 only
with preview, approval, bounded folder-scoped execution, and rollback
guarantees.

**Exit criteria:**

- [ ] Every mutation is previewable and attributable, and is either
  recoverable under its recorded guarantee or separately approved as
  irreversible.
- [ ] Every execution batch declares its roots, action and in-flight byte
  limits, minimum free-space reserve, and peak additional-space estimate.
- [ ] Lossy and metadata-changing actions use versioned profiles with
  reproducible validation and explicit source-retention policy.
- [ ] Compatibility, migration, and failure recovery are proven before v1.

**Current evidence:**

- #75 completed the bounded batching, perceptual-validation, and metadata-policy
  plan without granting mutation authority through PR #76 at `21a0583`.
- #78 completed the contract-only static PNG candidate preparation seam through
  PR #79 at `d67250c`. It delivers no encoder or candidate output.
- #80 completed bounded read-only source/candidate PNG byte validation through
  PR #82 at `5be461c`. It does not generate candidates or attest a host
  filesystem/process boundary.
- #83 completed the capability matrix and optimizer-strategy documentation
  through PR #84 at `95bbe19`; #85 restored deterministic performance evidence
  through PR #86 at the pinned `main` revision `7de8483`.
- #65 owns the fixture branch that gates #94; #87 records the reconciled
  handoff; #88 through #96 own the remaining product checkpoints below.
  Transactional `v0.2`, lossless-image `v0.3`, and stable beta/v1 remain
  planned work.

<!-- roadmap-step
id: OPT-Q06
status: complete
depends_on: [OPT-Q01]
issues: [28]
-->
#### OPT-Q06 — Complete production site delivery

**State:** `complete`

**Depends on:** `OPT-Q01`

**Outcome:** Issue #28 completes production-domain, DNS, TLS, accessibility,
performance, redirect, and rollback evidence for the already composed site.

**Exit criteria:**

- [x] Production publication and rollback are proven on the organization domain.

**Current evidence:**

- Issue #28 closed through PR #63 after canonical metadata, preview artifacts,
  live validation, and rollback evidence were aligned with the pinned Pages
  workflow.

### Operator-ready execution chain

The dependency order below is authoritative for the current implementation
queue. An issue becoming ready does not grant authority owned by a later issue.

| Gate | Owning issue | Exit delivered by that issue |
| --- | --- | --- |
| 1 | [#88](https://github.com/egohygiene/optiflow/issues/88) | Deterministic filesystem, path, state, and removable-volume corpus foundations; read-only only. |
| 2 | [#89](https://github.com/egohygiene/optiflow/issues/89) | Qualified external-drive read-only pilot and signed `v0.1.1`; no space is reclaimed. |
| 3 | [#90](https://github.com/egohygiene/optiflow/issues/90) | Versioned execution/approval contracts and a fully non-mutating dry run. |
| 4 | [#91](https://github.com/egohygiene/optiflow/issues/91) | First bounded mutation: approved exact-duplicate quarantine with durable evidence. |
| 5 | [#92](https://github.com/egohygiene/optiflow/issues/92) | Status, idempotent resume, restore, owned cleanup, and injected-fault recovery. |
| 6 | [#96](https://github.com/egohygiene/optiflow/issues/96) | Separately previewed and authorized irreversible quarantine finalization. |
| 7 | [#93](https://github.com/egohygiene/optiflow/issues/93) | Disposable removable-volume qualification and signed exact-deduplication `v0.2.0`. |
| Parallel after relevant #65 fixtures | [#94](https://github.com/egohygiene/optiflow/issues/94) | Source-preserving OxiPNG candidates; no replacement authority. |
| Join after #93 and #94 | [#95](https://github.com/egohygiene/optiflow/issues/95) | Transactional, independently validated lossless PNG replacement and signed `v0.3.0`. |

This produces four ordered product milestones:

1. #88 and #89 qualify the read-only external-drive product.
2. #90, #91, #92, #96, and #93 deliver recoverable exact-duplicate
   reclamation with an explicit irreversible boundary.
3. #94 produces validated, source-preserving candidates after its relevant #65
   fixtures are ready; #95 reuses the #93 transaction engine after #93 and #94.
4. Later image and audio/video profiles are not implementation-ready. #65 owns
   their reusable fixture families; #61 owns the post-roadmap audit and bounded
   follow-up issue creation. Neither issue grants product capability.

### Truth and scheduling boundaries

| State | Exact evidence or owner |
| --- | --- |
| Released | `v0.1.1` source `b82599a2231e997d42fd9f26f4b59587f4ae14cf`, annotated tag object `e14acbcdf14a92e28f4efed7ebaf2a3f3d905cf0`, and verified signed release-bundle evidence. The Git tag itself is not claimed to be signed. |
| Included since `v0.1.0` | #75, #78, #80, #83, #85, #88, and #89 preparation are included in the immutable `v0.1.1` source. Later `main` changes require their own release evidence. |
| Development source | #90 adds [execution previews](docs/execution-dry-run.md); #91 adds [Linux-only bounded quarantine](docs/execution-quarantine.md) with separate v2 journal evidence. Neither is in the published v0.1.1 bundle. |
| Next / planned | #96 review → #93, then #94 → #95 under the documented gates. |
| Unsupported today | Candidate production, optimization execution, replacement, automatic resume/restore, irreversible finalization, and measured physical-space reclamation. |

[Issue #60](https://github.com/egohygiene/optiflow/issues/60) remains gated on
the shared ADR system and is not part of this product chain. [Issue
#61](https://github.com/egohygiene/optiflow/issues/61) remains gated until the
active Flow-suite roadmap completes; it is the final repository/backlog audit,
not an implementation shortcut.

### Roadmap-to-issue handoff

- A step is complete only when its exit criteria and required evidence are satisfied; commit count never determines progress.
- Ready steps without an issue are candidates for the private, duplicate-aware roadmap.issue-plan.json dry run. Planned steps remain preview-only unless a reviewer explicitly opts them in with issue_policy: propose.
- Issue creation or reconciliation requires human approval or an explicitly authorized Pace operation and returns issue references through a reviewable roadmap pull request.
- Pull requests and commits should include Roadmap-Step: <ID>; historical evidence may be linked through existing issue and pull-request relationships.
- Public rendering uses only allowlisted build-time evidence and never places a GitHub token or private issue plan in the browser artifact.

<!-- END ROADMAP EXECUTION SNAPSHOT -->

> Observe first. Prove relationships. Plan explicitly. Mutate transactionally.

This document defines the product and release roadmap for `optiflow` itself.
It covers the CLI, domain model, state, safety, media adapters, validation,
distribution, and release lifecycle required to make the tool dependable.

It intentionally excludes organization-wide automation, shared repository
infrastructure, websites, dashboards, and work owned by other repositories.
Repository-local automation required to test, package, secure, and release
`optiflow` remains in scope.

## Strategic Architecture Horizon

### Now — Prove the read-only product boundary

- Complete the `v0.1.x` evidence, diagnostics, contracts, documentation,
  packaging, and supported-platform foundation.
- Keep source-media authority read-only while users validate whether inventory,
  exact relationships, and review plans solve the intended problem.
- Publish one independently useful CLI and static product surface.
- Establish the architecture corpus manually while Aether and Holon contracts
  mature elsewhere.

### Next — Earn transactional authority

- Implement recoverable exact-duplicate resolution as one coherent transaction
  system with current preconditions, byte confirmation, validation, durable
  attempts, commit records, interruption, and recovery.
- Add specialized media adapters only through typed capability boundaries.
- Publish signed, verified packages and an OCI workload without changing domain
  semantics.

### Later — Expand relationships and execution forms

- Add lossless and policy-driven media optimization.
- Add reviewable perceptual, derivation, and containment evidence.
- Improve collection identity, scale, and portable evidence.
- Allow Realm, Relay, Flow, and infrastructure repositories to schedule the
  same released contract locally or in cloud-native environments.

### Maybe — Evidence-gated platform expansion

- Distributed analysis, shared state, watch mode, graphical review, and
  sandboxed hostile-media processing remain candidates.
- Adopt a CNCF project only when a concrete capability need, ownership boundary,
  operational model, and exit strategy are understood.
- Keep Kubernetes, service meshes, and multi-cloud abstractions outside the
  application core unless evidence shows that they solve a product problem.

## Roadmap contract

This roadmap is:

- Ordered by safety and dependency, not by calendar date.
- A statement of intent rather than a compatibility guarantee.
- Expected to evolve as implementation evidence exposes better boundaries.
- Complete only when each release satisfies its exit criteria.
- Designed so each unchecked item can become one or more focused GitHub issues.

Release scope may move, but safety invariants must not be weakened to meet a
version target.

### Status legend

- [x] Implemented in the current codebase.
- [ ] Planned but not yet implemented.

## Product vision

`optiflow` will be a local-first media decision engine for disorganized image,
audio, and video collections. It will inventory real content, prove or score
relationships, estimate meaningful storage outcomes, generate explainable
plans, and execute approved changes with durable validation and recovery.

The mature tool should answer five questions:

1. What media is present, regardless of filename extension?
2. Which files are provably identical, related, derived, or potentially
   contained within one another?
3. What storage can actually be reclaimed without overstating savings from
   hard links, sparse files, clones, or filesystem behavior?
4. Which transformations satisfy an explicit preservation, archive, delivery,
   or pipeline policy?
5. Can every approved mutation be explained, validated, interrupted safely,
   audited, and recovered when recovery was requested?

## Product boundaries through `v1.0.0`

`optiflow` owns:

- Filesystem discovery and collection policies.
- Content inventory and normalized media descriptors.
- Exact and perceptual relationship evidence.
- Durable local state, immutable artifacts, and cache invalidation.
- Explainable plan generation and approval boundaries.
- Transactional execution, validation, commit, recovery, and reporting.
- Capability-driven adapters around specialized media tools.
- Stable human and machine-readable CLI contracts.
- Built-in profiles with explicit preservation and quality policies.

`optiflow` delegates:

- Codec implementations and media decoding.
- Specialized image encoders and optimizers.
- Container and stream inspection.
- Perceptual quality metrics and audio fingerprint generation.

`optiflow` is not intended to become:

- A media library, catalog browser, or digital asset manager.
- A photo editor, nonlinear video editor, or audio workstation.
- A cloud synchronization or backup service.
- A codec or encoder implementation.
- A general-purpose disk cleaner.
- An opaque automatic deletion system.
- A promise that one format or profile is universally best.

## Non-negotiable safety invariants

Every release must preserve these rules:

- Scanning is read-only with respect to source media.
- Detection, planning, approval, execution, and commit remain separate phases.
- A plan is immutable evidence, not implicit permission to mutate files.
- No perceptual score, filename, duration, dimension, or partial fingerprint
  can prove byte identity.
- Exact identity requires equal logical size and a complete cryptographic hash;
  destructive resolution additionally requires apply-time byte comparison.
- Every mutating action re-proves its preconditions immediately before use.
- Changed, missing, replaced, or ambiguous inputs cause the affected action to
  fail closed.
- Generated output is written away from the source, synchronized, validated,
  and only then committed.
- A failed validation never replaces the source.
- Recovery guarantees are stated per action and never implied.
- Perceptual, containment, and quality judgments remain explainable and
  detector-specific.
- Metadata, color, animation, streams, chapters, subtitles, attachments,
  sidecars, paired assets, and filesystem attributes are preserved or changed
  only by explicit policy.
- External tools are invoked without a shell and with recorded versions,
  capabilities, arguments, timeouts, and outcomes.
- Machine-readable artifacts remain schema-versioned independently from the
  binary version.

## Release map

| Release | Theme | Primary outcome |
| --- | --- | --- |
| `v0.1.0` | Read-only proof | Inventory and exact duplicate plans. |
| `v0.1.1` | Read-only pilot | Published native qualification, signed packaging, and verified upgrade/rollback. |
| Later `v0.1.x` | Foundation | Further accuracy, diagnostics, security, and packaging. |
| `v0.2.0` | Transactions | Recoverable exact duplicate resolution. |
| `v0.3.0` | Lossless images | Transactional image optimization. |
| `v0.4.0` | Image profiles | Archive, delivery, and pipeline conversions. |
| `v0.5.0` | Audio and video | Stream-aware optimization and validation. |
| `v0.6.0` | Relationships | Reviewable similarity and containment evidence. |
| `v0.7.0` | Collections | Scale, identity, and portable state. |
| `v0.8.0` | Policy and UX | Understandable and automation-safe workflows. |
| `v0.9.0` | Stable beta | Freeze and prove intended `v1` contracts. |
| `v1.0.0` | General availability | Stable macOS and Linux tool. |

Versions after `v0.1.1` describe intended sequencing. A release may be split
when doing so produces a smaller independently safe increment.

## Cross-cutting workstreams

These workstreams span multiple milestones and should be considered whenever a
feature is designed.

### Safety and transactions

- Immutable observations and plans.
- Apply-time preconditions and time-of-check/time-of-use defenses.
- Temporary artifacts, synchronization, validation, and atomic commit where
  the filesystem supports it.
- Explicit behavior when an operation crosses filesystem boundaries.
- Durable execution journals and recovery after process interruption.
- Idempotent resume behavior and safe cleanup of abandoned temporary files.
- Recoverable defaults and separately authorized irreversible actions.

### Evidence and explainability

- Detector name, version, parameters, inputs, and evidence recorded together.
- No universal interpretation of a perceptual score.
- Human reports explain why each relationship or action exists.
- JSON artifacts expose the same material evidence as human output.
- Storage estimates distinguish logical bytes, allocated bytes, and estimated
  reclaimable bytes when the platform provides enough evidence.

### State and compatibility

- Forward-only, tested SQLite migrations.
- Explicit schema identifiers for run, report, plan, execution, and recovery
  artifacts.
- Compatible additive changes within a schema major version.
- Intentional migration commands or release notes for breaking changes.
- Cache keys include every input that can change an analysis result, including
  adapter version and parameter hashes.

### Adapter architecture

- Capability discovery instead of assumptions based on executable presence.
- Typed requests and normalized results around every external tool.
- Version and build-feature provenance stored in plans and executions.
- Configurable timeouts, output limits, and cancellation.
- Clear distinction between unavailable, unsupported, failed, and invalid
  adapter results.
- Deterministic software paths by default where reproducibility matters;
  hardware acceleration must be explicit and recorded.

### Quality engineering

- Unit tests for domain rules and policy evaluation.
- Contract tests for schemas, migrations, and adapter parsing.
- Integration tests with controlled tool fixtures.
- Synthetic end-to-end tests for every supported action class.
- Failure-injection tests for interruption, disk exhaustion, stale plans,
  permission changes, adapter hangs, malformed media, and disconnected volumes.
- Property and fuzz testing for parsers, manifests, paths, and state machines.
- Performance regression fixtures for large collections and large files.

### Release engineering

- Reproducible release builds for supported platforms and architectures.
- Checksums, provenance, software bill of materials, and signed release
  artifacts when the release platform supports them.
- Automated changelog and release-note generation from conventional commits.
- Installation, upgrade, rollback, and uninstall documentation.
- A release checklist that proves schemas, migrations, CLI help, licenses,
  packaging, and smoke tests before publication.

## `v0.1.0` — read-only exact-duplicate MVP

**Status:** released on 2026-09-12 from
`f04c82a0b0c677a2939ea351c4219602cd7181af`. The public release includes
checksums, SBOM, provenance, and a signed release-subject bundle. The annotated
tag object is not itself claimed to be signed.

### Goal

Deliver useful storage intelligence without granting the tool authority to
change source media.

### Implemented capabilities

- [x] Create a Rust library and CLI with `unsafe_code` forbidden.
- [x] Support macOS and Linux code paths.
- [x] Add `doctor`, `scan`, `report`, `plan exact-duplicates`, and
  `cache status` commands.
- [x] Discover multiple file and directory inputs recursively.
- [x] Avoid symbolic links, hidden trees, and filesystem crossings by default.
- [x] Classify actual content independently from filename extension.
- [x] Collect optional normalized media metadata from `ffprobe` JSON.
- [x] Persist runs, observations, exact groups, and unchanged-path cache entries
  in local SQLite state.
- [x] Narrow exact candidates by size before complete hashing.
- [x] Calculate complete streaming BLAKE3-256 hashes for candidates.
- [x] Produce evidence-backed exact duplicate groups and potential logical
  reclaimable-byte totals.
- [x] Write immutable run, report, and review-plan artifacts atomically.
- [x] Publish related artifacts through staged, digest-verified commit markers
  with crash and disk-full recovery semantics.
- [x] Include stale-plan, re-hash, and byte-confirmation requirements in each
  planned group.
- [x] Publish versioned JSON schemas for run, report, and plan artifacts.
- [x] Provide strict formatting, lint, unit, integration, and smoke gates.

### `v0.1.0` exit criteria

- [x] Identical files produce a single exact group.
- [x] Same-length files with different content remain separate.
- [x] Missing `ffprobe` does not block exact duplicate analysis.
- [x] Spaces and Unicode paths are covered by the end-to-end smoke test.
- [x] Scanning and planning leave all source files unchanged.

## `v0.1.x` — public-release hardening

**Goal:** make the read-only foundation accurate enough to trust and simple
enough to install before mutation is introduced.

**2026-09-25 reconciliation:** Checked release and validation items below are
backed by completed #26 and #27, the public `v0.1.0` bundle, and green workflows
at the pinned `main` revision. Remaining unchecked filesystem/corpus work is
owned by #88; packaged external-drive qualification, clean-install/upgrade
evidence, and `v0.1.1` are owned by #89. Unchecked items are planned work, not
evidence that the already published `v0.1.0` release is pending.

### Inventory correctness

- [x] Record stable platform file identity where available: device, inode or
  file ID, link count, and filesystem identifier.
- [x] Detect multiple paths to the same hard-linked file and avoid presenting
  them as independent physical copies.
- [x] Report logical size separately from allocated size when supported.
- [x] Detect or conservatively disclose sparse files, copy-on-write clones, and
  reflinks whose physical savings cannot be inferred from logical size alone.
- [x] Refuse to claim exact reclaimable physical bytes when the filesystem does
  not expose enough information.
- [x] Detect files that change during hashing and mark their evidence stale.
- [x] Bind content, identity, allocation, and optional probe evidence to one
  opened handle with bounded whole-attempt retries.
- [ ] Define duplicate path normalization for case-insensitive filesystems,
  relative paths, Unicode, and repeated inputs.
- [ ] Add structured warnings for unsupported filesystem metadata.
- [x] Make partial and interrupted runs visible through typed CLI outcomes and
  persisted run status.

### CLI and diagnostics

- [x] Publish a stable exit-code taxonomy for success, partial success, invalid
  input, unavailable capability, stale state, and internal failure.
- [ ] Add `--quiet`, verbosity, and structured diagnostic behavior without
  contaminating JSON standard output.
- [ ] Add command examples and remediation guidance to `doctor`.
- [ ] Report binary version, schema support, state location, database status,
  filesystem assumptions, and discovered adapter capabilities.
- [ ] Add shell completion generation and manual-page generation.
- [ ] Add a privacy-safe diagnostic bundle command with an explicit preview of
  included data.

### Configuration

- [x] Define precedence for built-in defaults, configuration file, environment
  variables, and CLI flags.
- [x] Add `config show`, `config explain`, and `config validate` commands.
- [ ] Add a dedicated `config paths` command.
- [x] Keep configuration optional; the default scan remains conservative.
- [x] Version configuration files and reject unknown safety-critical values.
- [x] Record the effective policy and its fingerprints in every new run.

### Release and supply-chain foundation

- [x] Add `CHANGELOG.md`.
- [x] Add `SECURITY.md` and a repository-local release checklist.
- [x] Enforce the declared minimum supported Rust version in CI.
- [x] Check dependency licenses, advisories, duplicate versions, and source
  policies.
- [x] Generate optimized binaries for supported macOS and Linux architectures.
- [x] Produce release archives, SHA-256 checksums, build provenance, and an
  SBOM.
- [ ] Validate a clean install and first-run smoke test from packaged artifacts.
- [x] Document source installation and prebuilt binary installation.
- [x] Define patch-release and security-fix procedures.
- [ ] Decide whether and when to publish the Rust package; do not make the Rust
  library API stable merely by publishing the CLI package.

### Test expansion

- [ ] Add fixtures for empty files, huge sparse files, hard links, symbolic
  links, permission failures, disappearing files, invalid media, and files that
  change during hashing.
- [x] Test Linux and macOS path and filesystem behavior independently.
- [x] Add schema validation for every emitted artifact in CI.
- [ ] Test SQLite migrations from every previously released schema.
- [x] Establish a performance baseline for file discovery, candidate hashing,
  cache reuse, memory use, and artifact size.

### `v0.1.x` exit criteria

- [x] A public release can be installed from a versioned artifact and verified
  by checksum.
- [x] Duplicate and reclaimable-space reporting is hard-link aware and honest
  about unknown physical allocation.
- [x] All emitted JSON validates against its declared schema.
- [x] The CLI has documented exit codes and keeps machine output clean.
- [ ] Supported platforms pass clean-install and upgrade smoke tests.

## `v0.2.0` — transactional exact-duplicate resolution

**Goal:** introduce the first source mutation through one narrow,
evidence-complete, recoverable workflow.

### Execution domain

- [ ] Add schema-versioned `ExecutionRun`, `Attempt`, `Artifact`,
  `ValidationResult`, `CommitRecord`, and `RecoveryRecord` entities.
- [ ] Add an explicit `apply --plan <path-or-id>` boundary.
- [ ] Require plans to declare their action type, mutation authority, policy,
  source run, evidence, preconditions, and expected storage outcome.
- [ ] Bind each approved batch to explicit roots or subtrees, selected actions,
  maximum action count, maximum in-flight files and bytes, per-filesystem
  capacity limits, and a minimum free-space reserve.
- [ ] Verify plan schema, source identity, supported action versions, and policy
  compatibility before execution begins.
- [ ] Re-stat, re-hash, and byte-compare exact candidates immediately before
  each destructive commit.
- [ ] Detect path replacement and link substitution between verification and
  commit as far as supported by the host platform.
- [ ] Write a durable execution journal before the first source mutation.
- [ ] Make execution resumable and idempotent at action boundaries.
- [ ] Handle termination signals without claiming an in-flight action was
  committed.

### Resolution policies

- [ ] Provide a non-mutating `apply --dry-run` that performs all feasible
  validation and space checks.
- [ ] Make a recoverable quarantine policy the default mutating strategy.
- [ ] Require the quarantine location and whether it shares a filesystem with
  the source to be explicit in the plan.
- [ ] Use atomic same-filesystem moves when available.
- [ ] For cross-filesystem quarantine, copy to a temporary destination,
  synchronize it, verify full content, commit the destination, and only then
  remove the source.
- [ ] Add `restore` with collision-safe destination handling and preconditions.
- [ ] Add separately authorized permanent deletion with prominent dry-run and
  no implied recovery guarantee.
- [ ] Never treat the deterministic review `keep_path` as a quality decision;
  require a declared keeper-selection policy or reviewed plan.
- [ ] Support skip, fail-fast, and continue-independent-actions policies.

### Space and filesystem safety

- [ ] Estimate temporary, quarantine, database, and safety-margin space before
  execution, including adapter-declared temporary, backup, and other working
  artifacts; reject tools that may write to undeclared locations.
- [ ] Publish peak storage accounting per affected filesystem that
  distinguishes logical and allocated bytes, baseline sources, staged
  candidates, adapter working artifacts, committed replacements whose
  originals remain in quarantine, delayed same-filesystem reclamation,
  cross-filesystem copies, journal/database growth, and the safety margin;
  report shared extents and unmeasurable allocation as unknown rather than as
  savings.
- [ ] Provide a sequential one-action-at-a-time mode that bounds active scratch
  space to the current action's candidate, copy, and declared adapter working
  artifacts plus journal/database growth and safety margin; include retained
  quarantine and previously committed outputs separately in the batch peak.
- [ ] Recheck measured capacity and the configured free-space floor before
  every action and on resume; pause or fail closed before mutation when the
  next action's projected usage would violate either bound, and monitor
  tool-owned output where the platform supports it.
- [ ] Refuse actions when required space is unavailable or cannot be measured
  safely.
- [ ] Distinguish projected logical savings from physical savings.
- [ ] Detect read-only volumes, disconnected inputs, permission changes, and
  unsupported atomicity.
- [ ] Preserve configured ownership, permissions, timestamps, and extended
  attributes or report why preservation is impossible.

### Recovery and audit

- [ ] Add `execution status`, `execution report`, `resume`, and `restore`
  commands.
- [ ] Record every attempted action and its terminal state.
- [ ] Retain enough provenance to explain what changed, when, why, with which
  binary, and under which effective policy.
- [ ] Provide explicit cleanup for completed or abandoned temporary artifacts.
- [ ] Never clean an artifact whose ownership or execution state is ambiguous.

### Failure testing

- [ ] Inject stale plans, modified files, renamed paths, permission changes,
  insufficient space, failed synchronization, interrupted moves, interrupted
  copies, database contention, and volume disconnects.
- [ ] Prove folder and subtree boundaries and action-count and in-flight-byte
  limits are hard invariants after planning or resume; prove execution refuses
  to start or resume when measured or projected capacity violates the approved
  bounds, and stops safely when monitored tool-owned output crosses a hard
  limit. Treat capacity consumed concurrently by other processes as an
  explicit external risk rather than a guarantee Optiflow can make.
- [ ] Prove that validation failure leaves the source unchanged.
- [ ] Prove that resuming does not repeat a committed mutation.
- [ ] Prove restore behavior for same- and cross-filesystem quarantine.

### `v0.2.0` exit criteria

- [ ] No source mutation occurs without an approved, versioned plan.
- [ ] Every exact candidate is re-proven and byte-confirmed before commit.
- [ ] Interrupted executions can be inspected and safely resumed or recovered.
- [ ] Quarantined files can be restored according to the recorded guarantee.
- [ ] Permanent deletion is explicit, separately authorized, and covered by
  destructive-path tests.

## `v0.3.0` — transactional lossless image optimization

**Goal:** reuse the execution engine to reduce supported image sizes without an
intentional loss of decoded image content.

### Image inventory

- [ ] Normalize image format, dimensions, bit depth, color model, alpha,
  animation, frame count, orientation, embedded profiles, and metadata facts.
- [ ] Detect multi-frame and animated images before selecting an optimizer.
- [ ] Inventory RAW files and paired assets without modifying them by default.
- [ ] Identify sidecar relationships conservatively and keep them attached to
  the plan.
- [ ] Distinguish encoded-byte losslessness from decoded-pixel equivalence.

### Adapter framework

- [ ] Define typed adapter capability, request, result, error, and tool-record
  contracts.
- [ ] Implement capability discovery and version capture for OxiPNG.
- [ ] Add a general image inspection/decoding adapter where needed for
  validation.
- [ ] Permit optional platform-specific adapters only behind the same contract;
  they must not become foundational dependencies.
- [ ] Record executable identity, version, capabilities, arguments, runtime,
  exit status, and bounded standard-error output.

### Profiles and planning

- [ ] Add named, versioned optimization profiles.
- [ ] Begin with conservative lossless PNG optimization.
- [ ] Make metadata, color-profile, animation, alpha, and filesystem-attribute
  behavior explicit in each profile.
- [ ] Skip files with no expected benefit unless the user requests validation
  only.
- [ ] Include predicted output size, required temporary space, adapter
  capability requirements, and validation policy in each action.
- [ ] Never label a lossy transformation as lossless because it appears
  visually unchanged.

### Validation and commit

- [ ] Write optimized output to a same-filesystem temporary artifact when
  replacement atomicity is required.
- [ ] Validate output existence, type, dimensions, frames, alpha, orientation,
  color information, metadata policy, and complete decode.
- [ ] Compare decoded pixels where the profile promises pixel equivalence.
- [ ] Require the output to be smaller by a configured threshold before commit.
- [ ] Preserve the original or quarantine it according to the approved plan.
- [ ] Record the rejected output when configured for debugging, otherwise clean
  it safely.

### `v0.3.0` exit criteria

- [ ] Supported lossless profiles produce completely decodable outputs that
  satisfy every declared invariant.
- [ ] An output that is larger, incomplete, or policy-invalid never replaces
  its source.
- [ ] Interrupted optimization is safely resumable or recoverable.
- [ ] Reports distinguish encoded-byte savings from decoded-content guarantees.

## `v0.4.0` — image transformation and delivery profiles

**Goal:** support intentional image conversion and lossy compression without
pretending one output format is correct for every use case.

### Profile model

- [ ] Define profile intents such as preservation, archive derivative, balanced
  delivery, aggressive delivery, and pipeline intermediate.
- [ ] Version every built-in profile independently from the binary.
- [ ] Allow custom profiles with strict schema validation.
- [ ] Make source retention, metadata, privacy, color, animation, alpha,
  compatibility, quality, size, and extension policies explicit.
- [ ] Record why a codec and container were selected for each input.
- [ ] Treat normalization as a policy choice, not a universal default.

### Encoders and formats

- [ ] Add capability-driven JPEG optimization and encoding.
- [ ] Add palette-reduction support as an explicitly lossy PNG profile.
- [ ] Add modern delivery formats only after compatibility and metadata
  behavior are defined and tested.
- [ ] Preserve animated inputs unless the selected profile explicitly permits
  flattening or animation conversion.
- [ ] Preserve originals by default for lossy and format-changing actions.

### Quality validation

- [ ] Define detector-specific visual quality thresholds per profile.
- [ ] Select full-reference perceptual validators through typed, versioned
  adapter capabilities; evaluate SSIMULACRA 2.1 as the initial still-image
  candidate without declaring any metric universally authoritative.
- [ ] Calibrate thresholds against documented fixture corpora, including the
  original/candidate pairs tracked by issue #65, and retain review-required
  outcomes for content outside the calibrated domain.
- [ ] Combine structural invariants with quality metrics; neither alone is
  sufficient.
- [ ] Detect unintended resizing, cropping, orientation changes, alpha loss,
  gamut changes, banding, and animation loss.
- [ ] Store quality tool identity, model identity and immutable model-content
  digest, preprocessing and color-space policy, parameters, threshold, score,
  applicability limits, and results with the execution.
- [ ] Start new or materially changed quality profiles in review-required mode;
  require corpus calibration and explicit approval, encoded in the immutable
  plan or effective policy, before unattended commits.
- [ ] Add review-required outcomes for borderline results instead of silently
  accepting them.

### Metadata and privacy

- [ ] Add explicit `preserve`, `strip-private`, `allowlist`,
  `strip-all-removable`, and custom metadata policies.
- [ ] Define a typed, capability- and version-aware ExifTool adapter for
  supported formats. It operates only on staged candidates, never writes the
  source implicitly, and creates no backup outside the transaction boundary.
- [ ] Record privacy-preserving before/after metadata manifests containing tag
  identifiers or categories and their disposition, with values redacted or
  digested by default; permit raw values only under an explicit local
  diagnostic policy.
- [ ] Record the isolated metadata pass's signed logical and allocated size
  delta separately from encoding changes, together with pre/post candidate
  digests and size baselines; permit zero or negative savings.
- [ ] Protect orientation, capture time, copyright, color, and paired-asset
  metadata unless the profile says otherwise.
- [ ] Report metadata that cannot be represented in the target format.
- [ ] Re-run structural, decode, perceptual, metadata-policy, and size
  validation after the metadata pass and fail closed on unsupported or unsafe
  rewrites.
- [ ] Never claim complete privacy sanitization. Report which declared metadata
  carriers were inspected or removed and which residual, unsupported, or
  unknown surfaces remain.
- [ ] Require confirmation when a requested conversion would discard a feature
  the source contains.

### `v0.4.0` exit criteria

- [ ] Every lossy or format-changing action names the intended tradeoff.
- [ ] Originals are retained unless the plan explicitly authorizes replacement.
- [ ] Quality and metadata decisions are reproducible from recorded provenance.
- [ ] Reports attribute measured encoding changes and the metadata-pass size
  delta separately and disclose residual metadata.
- [ ] Unsupported source features fail closed or require explicit approval.

## `v0.5.0` — audio and video optimization

**Goal:** add stream-aware audio and video transformations using the same
plan/apply/validate/commit model.

### Media model

- [ ] Represent containers, programs, video streams, audio streams, subtitles,
  attachments, chapters, cover art, dispositions, language, time bases,
  duration, and rotation.
- [ ] Distinguish container conversion, stream copy, re-encoding, remuxing,
  resampling, channel changes, and loudness processing as separate actions.
- [ ] Detect variable frame rate, high dynamic range, interlacing, and unusual
  channel layouts before selecting a profile.
- [ ] Preserve masters and project intermediates by default.

### FFmpeg adapter

- [ ] Discover the installed FFmpeg/ffprobe version, build configuration,
  decoders, encoders, formats, filters, and hardware capabilities.
- [ ] Generate arguments from typed requests rather than interpolated command
  strings.
- [ ] Record complete stream mapping and prevent accidental stream omission.
- [ ] Add progress parsing, cancellation, bounded logs, and configurable
  timeouts.
- [ ] Make hardware encoding opt-in and record the hardware and driver context
  needed to interpret reproducibility.

### Profiles

- [ ] Add versioned archive-derivative, balanced, space-saver, web-delivery,
  and pipeline profiles only after their invariants are specified.
- [ ] Support stream-copy plans when conversion does not require re-encoding.
- [ ] Keep audio loudness normalization separate from transparent compression.
- [ ] Define subtitle, attachment, chapter, cover-art, language, metadata, and
  timestamp policies per profile.
- [ ] Refuse unsupported profiles before starting expensive work.

### Validation

- [ ] Validate container structure, expected streams, codec properties,
  dimensions, duration, timestamps, frame/sample counts where reliable, and
  complete decode.
- [ ] Detect truncation, missing streams, desynchronization, invalid timestamps,
  unexpected duration drift, and silent audio.
- [ ] Add reference-based visual quality measurement where the profile requires
  it.
- [ ] Add audio quality and loudness checks appropriate to the selected action.
- [ ] Evaluate versioned VMAF v1 models for video and ViSQOL modes for audio as
  profile-selected full-reference candidates; record immutable model-content
  digest, ViSQOL mode, preprocessing, resampling and downmix behavior, frame or
  sample coverage, and known applicability limits.
- [ ] Require every candidate action to meet its per-output acceptance policy;
  treat batch or whole-output aggregates as informational only. Use
  deterministic frame or audio windows and retain score distributions,
  low-percentile or worst-window evidence, and the aggregation policy.
- [ ] Route borderline, sparsely sampled, or out-of-domain metric results to
  review instead of treating one score as commit authority.
- [ ] Define tolerances explicitly and record all deviations.
- [ ] Compare final size and measured quality against plan thresholds before
  commit.

### Long-running execution

- [ ] Persist progress without making partial output appear committed.
- [ ] Resume at action boundaries; only claim within-file resume when the
  underlying operation provides a verifiable continuation contract.
- [ ] Re-estimate disk requirements as outputs are produced.
- [ ] Enforce the approved batch's in-flight file/byte limits and free-space
  floor throughout long-running execution.
- [ ] Handle thermal, power, and cancellation signals conservatively when the
  platform exposes them.

### `v0.5.0` exit criteria

- [ ] No expected stream or media feature is discarded implicitly.
- [ ] Every committed output completes structural and decode validation.
- [ ] Lossy outputs meet the declared profile thresholds and preserve their
  source according to policy.
- [ ] Adapter provenance is sufficient to reproduce or explain the result.

## `v0.6.0` — perceptual relationships and containment

**Goal:** surface related media for review while maintaining a hard boundary
between similarity evidence and exact identity.

### Evidence framework

- [ ] Add versioned `RelationshipEvidence` with detector-specific kinds,
  parameters, scores, thresholds, and confidence explanations.
- [ ] Support multiple independent evidence items without collapsing them into
  one opaque universal score.
- [ ] Record preprocessing steps so fingerprints can be invalidated correctly.
- [ ] Keep detector upgrades from silently reinterpreting historical evidence.
- [ ] Add explicit `exact`, `near-identical`, `similar`, `derived`,
  `contained`, `unrelated`, and `unknown` semantics where evidence supports
  them.

### Image similarity

- [ ] Add perceptual fingerprints suitable for resized, recompressed, and
  mildly edited images.
- [ ] Account for crop, rotation, mirroring, alpha, animation, and color changes
  through detector-specific strategies.
- [ ] Generate contact sheets or review manifests without requiring a GUI.
- [ ] Never auto-delete an image based only on perceptual similarity.

### Audio similarity

- [ ] Add an optional Chromaprint adapter for near-identical recordings.
- [ ] Normalize duration and offset evidence without treating metadata matches
  as content proof.
- [ ] Distinguish alternate encodes from edits, excerpts, remixes, and unrelated
  recordings when possible; otherwise report `unknown`.
- [ ] Never infer semantic similarity from an acoustic fingerprint designed for
  recording identity.

### Video similarity and containment

- [ ] Combine sampled visual fingerprints, audio evidence, timing, and stream
  facts through explainable detectors.
- [ ] Detect alternate encodes and resized or watermarked variants.
- [ ] Detect time-aligned excerpts and candidate subsection containment.
- [ ] Confirm containment candidates with denser evidence around proposed
  boundaries.
- [ ] Report confidence and blind spots for videos lacking audio or stable
  visual content.

### Review planning

- [ ] Add review-only plans for all perceptual and containment relationships.
- [ ] Let users declare keeper preferences without describing them as objective
  quality truth.
- [ ] Require a later exact or user-approved resolution plan before mutation.
- [ ] Preserve every detector result used to justify a review decision.

### `v0.6.0` exit criteria

- [ ] Similarity results identify their detector and explain their meaning.
- [ ] Thresholds are calibrated against documented fixture corpora.
- [ ] False-positive and false-negative behavior is measured and published.
- [ ] No perceptual or containment result directly authorizes deletion.

## `v0.7.0` — collection scale, identity, and portable state

**Goal:** make repeated analysis dependable across large collections, moved
files, removable volumes, and evolving tool capabilities.

### Collection model

- [ ] Add named collections with roots, filesystem identity, policy, and scan
  history.
- [ ] Register removable volumes without placing the primary database on them
  automatically.
- [ ] Detect volume identity changes and path reuse.
- [ ] Add portable, schema-versioned collection manifests with explicit export
  and import.
- [ ] Merge imported evidence without trusting unverified source paths.

### Content identity and cache

- [ ] Recognize moved or renamed content through content-addressed evidence.
- [ ] Separate path observations from reusable content objects in persistent
  state.
- [ ] Include detector, adapter, profile, and parameter versions in cache keys.
- [ ] Add cache inspection, pruning, verification, export, and rebuild commands.
- [ ] Define retention policies for historical runs, logs, fingerprints,
  temporary artifacts, and reports.

### Performance and scale

- [ ] Add bounded worker pools and explicit I/O, CPU, memory, and external-tool
  concurrency controls.
- [ ] Avoid excessive seek contention when several files share one physical
  device.
- [ ] Stream or page large reports instead of requiring all observations in
  memory.
- [ ] Add incremental scans and change-aware collection refresh.
- [ ] Support cancellation with durable partial-run state.
- [ ] Benchmark representative SSD, spinning-disk, removable, and large-file
  workloads without claiming universal numbers.

### State durability

- [ ] Add database integrity verification and supported repair/export paths.
- [ ] Test migration rollback strategy even when migrations themselves remain
  forward-only.
- [ ] Detect unsupported network-filesystem state locations and fail with
  actionable guidance.
- [ ] Document database backup and restoration.

### `v0.7.0` exit criteria

- [ ] Large scans stay within documented memory and concurrency bounds.
- [ ] Moved files can reuse valid content evidence without confusing path
  history.
- [ ] Removable collection state can be exported and re-verified safely.
- [ ] Cache lifecycle operations cannot silently erase authoritative execution
  or recovery records.

## `v0.8.0` — policy, review, and automation-safe UX

**Goal:** make advanced use cases approachable while preserving deterministic
CLI and pipeline behavior.

### Policy system

- [ ] Add schema-versioned reusable policies for discovery, evidence, keeper
  selection, optimization, metadata, validation, storage, recovery, and
  failure handling.
- [ ] Provide a command that resolves and prints the effective policy before a
  run.
- [ ] Reject conflicting or incomplete safety-critical policies.
- [ ] Allow per-collection overrides without hidden global behavior.
- [ ] Include the complete effective policy or immutable reference in every
  plan.

### Review experience

- [ ] Add plan summaries grouped by risk, action type, media type, projected
  outcome, and review requirement.
- [ ] Add include/exclude decisions without mutating the original plan; produce
  a derived approved plan with provenance.
- [ ] Add stable diff output between reports, plans, and executions.
- [ ] Add paginated or interactive terminal review only if it remains usable
  through a non-interactive equivalent.
- [ ] Make dangerous actions visually and structurally distinct.

### Automation contract

- [ ] Guarantee one complete JSON result on standard output in JSON mode and
  send diagnostics elsewhere.
- [ ] Support non-interactive execution only when every required decision is
  encoded in a validated plan and policy.
- [ ] Add machine-readable progress and event streams without breaking the
  final-result contract.
- [ ] Add explicit lock, concurrency, and already-running behavior.
- [ ] Define stable retryability and error categories.
- [ ] Ensure automation cannot bypass approvals required by the selected
  policy.

### `v0.8.0` exit criteria

- [ ] A complex plan can be reviewed and narrowed without hand-editing JSON.
- [ ] The effective policy is reproducible and attached to resulting evidence.
- [ ] Interactive and non-interactive flows produce equivalent domain actions.
- [ ] Automation receives stable events, errors, and terminal results.

## `v0.9.0` — stable-contract beta

**Goal:** freeze the intended `v1` surface and prove that real upgrades and
failures do not compromise user data.

### Interface freeze

- [ ] Inventory every CLI command, option, environment variable, configuration
  key, exit code, artifact schema, profile identifier, and state migration.
- [ ] Mark each surface stable, experimental, internal, or deprecated.
- [ ] Freeze `v1` run, report, plan, execution, and recovery schema semantics.
- [ ] Publish a deprecation policy and minimum support window.
- [ ] Preserve unknown additive fields when artifacts are read and re-emitted
  where round-tripping is promised.

### Compatibility matrix

- [ ] Define supported macOS versions and architectures.
- [ ] Define supported Linux architecture, libc, and distribution assumptions.
- [ ] Document filesystem guarantees and limitations for APFS, common Linux
  filesystems, removable media, and network filesystems.
- [ ] Test supported external-tool version ranges and capability differences.
- [ ] Verify configuration, database, and artifact upgrades from every public
  minor release.

### Reliability campaign

- [ ] Run destructive-path tests exclusively against disposable fixture
  filesystems.
- [ ] Add randomized state-machine testing across plan, apply, interrupt,
  resume, restore, and cleanup transitions.
- [ ] Fuzz adapter parsers, artifact readers, configuration, and path handling.
- [ ] Exercise multi-terabyte logical fixture sets without requiring equivalent
  physical test storage.
- [ ] Run long-duration soak tests for scan, hashing, and media transformation.
- [ ] Audit every filesystem mutation and external process invocation.
- [ ] Complete an independent threat-model and security review.

### Documentation and operations

- [ ] Publish a complete user guide, command reference, profile reference,
  safety guide, recovery guide, troubleshooting guide, and JSON contract.
- [ ] Provide migration and rollback guidance for the beta.
- [ ] Document performance expectations and known limitations honestly.
- [ ] Define bug-report data collection that defaults to local inspection and
  avoids exposing media paths without consent.

### `v0.9.0` exit criteria

- [ ] No unresolved critical data-loss or recovery defects remain.
- [ ] Every stable contract has compatibility tests.
- [ ] Upgrade, interruption, resume, restore, and rollback exercises pass on
  all supported platform classes.
- [ ] Release artifacts pass clean-machine installation and signature/checksum
  verification.

## `v1.0.0` — trustworthy general availability

**Goal:** ship a stable, supportable CLI that can inventory, deduplicate, and
optimize media under explicit policies without sacrificing evidence or
recoverability.

### Required product capabilities

- [ ] Read-only inventory and exact duplicate proof.
- [ ] Honest logical and physical storage reporting where measurable.
- [ ] Transactional exact-duplicate resolution with explicit recovery choices.
- [ ] Transactional supported image, audio, and video profiles.
- [ ] Structural, decode, metadata, and configured quality validation.
- [ ] Review-only perceptual and containment evidence.
- [ ] Named collection state, cache lifecycle, and portable evidence export.
- [ ] Human review and deterministic machine integration.

### Required release qualities

- [ ] Stable `v1` CLI, configuration, exit-code, profile, and JSON contracts.
- [ ] Tested forward migrations and documented backup/rollback procedures.
- [ ] Supported macOS and Linux installation artifacts with checksums,
  provenance, and SBOMs.
- [ ] Published security and vulnerability-response policy.
- [ ] Complete license attribution for bundled and external dependencies.
- [ ] Performance and resource-use documentation.
- [ ] Release notes that call out compatibility, migration, and safety changes.

### General-availability exit criteria

- [ ] Every `v0.9.0` beta exit criterion remains satisfied.
- [ ] No critical or high-severity unresolved security or data-integrity issue
  is known.
- [ ] The stable documentation matches the shipped binary and schemas.
- [ ] A clean install can scan, plan, dry-run, apply to disposable fixtures,
  interrupt, resume, restore, and verify resulting artifacts successfully.
- [ ] The maintainers can reproduce the release from its source revision.

## Post-`v1.0` candidates

These are deliberately uncommitted. They should be promoted only after the
stable core demonstrates demand and sufficient safety evidence.

- Windows support with a native filesystem and transaction model.
- Optional local graphical review client built on stable CLI contracts.
- Additional SDK roles or execution backends beyond the read-only v1 boundary.
- Sandboxed or isolated media adapters for hostile inputs.
- Distributed analysis with explicit trust and content-access boundaries.
- Watch mode for continuously changing collections.
- Policy packs for well-defined devices or delivery targets.
- Optional duplicate-content replacement with hard links or reflinks where the
  filesystem semantics and rollback behavior are safe and explicit.
- Filesystem-native snapshot integration.
- Additional quality metrics and domain-specific similarity detectors.

None of these candidates should delay a coherent `v1.0.0`.

## Release lifecycle

Every release should follow the same local lifecycle.

### 1. Define

- Confirm the release goal and non-goals.
- Create or update the feature specification and safety analysis.
- Identify affected CLI, configuration, schema, state, and adapter contracts.
- Define fixtures and failure cases before implementation.

### 2. Implement

- Land changes in independently reviewable increments.
- Update migrations and schemas with their producers and consumers.
- Keep external tool calls typed, bounded, and provenance-aware.
- Add user-facing documentation with the behavior it describes.

### 3. Validate

- Run formatting, strict linting, unit, integration, contract, migration,
  end-to-end, and relevant failure-injection tests.
- Validate emitted artifacts against their schemas.
- Test clean installation and upgrade from the previous public release.
- Verify that no test relies on user media or uncontrolled external state.

### 4. Package

- Build supported release targets from a tagged source revision.
- Generate archives, checksums, provenance, SBOMs, notices, and release notes.
- Verify packaged binaries rather than only build-tree binaries.
- Confirm version output, CLI help, completions, and manual pages.

### 5. Publish and observe

- Publish the tag and immutable release artifacts.
- Verify installation instructions on clean supported environments.
- Triage regressions by data-integrity and recovery risk first.
- Use patch releases for compatible fixes; move new behavior to the next minor
  release while the major version is zero.

## Versioning and compatibility policy

Before `v1.0.0`:

- Minor releases may change unstable interfaces when release notes and
  migrations make the change explicit.
- Patch releases should remain backward compatible and focus on fixes,
  documentation, packaging, and security updates.
- Artifact schema versions, profile versions, and database migrations evolve
  independently from the binary version.
- Experimental fields and commands must be marked as such.

At and after `v1.0.0`:

- Semantic Versioning applies to documented stable interfaces.
- Breaking stable CLI, configuration, artifact, profile, or state behavior
  requires a major release or a documented deprecation cycle.
- Additive schema changes preserve existing meaning within the same schema
  major version.
- Security or data-integrity fixes may disable unsafe behavior immediately;
  release notes must explain the compatibility impact.

The Rust crate's internal library API is not stable unless a future release
explicitly documents it as a supported public interface.

## Definition of done for every roadmap issue

A roadmap item is complete only when all applicable conditions are met:

- The behavior and non-goals are documented.
- Safety invariants and failure modes are identified.
- Domain, CLI, configuration, state, schema, and adapter changes are coherent.
- Tests cover the success path, boundaries, and material failures.
- Machine-readable output is schema-valid and human output is actionable.
- State migrations are forward-tested from every supported prior version.
- External capabilities and versions are discovered and recorded.
- No source mutation happens before validation and explicit authority.
- Documentation and examples match the final CLI.
- Formatting, strict linting, tests, smoke tests, and packaging checks pass.
- The change is represented in release notes or the changelog.

## Prioritization rules

When roadmap work competes, choose in this order:

1. Prevent or repair data loss, silent corruption, and false safety claims.
2. Preserve recovery, transaction, and schema integrity.
3. Correct false duplicate, relationship, quality, and storage evidence.
4. Maintain deterministic CLI and automation contracts.
5. Improve installation, diagnostics, and user comprehension.
6. Improve performance without weakening correctness.
7. Add new formats, profiles, detectors, and convenience features.

The central product rule remains simple: `optiflow` must earn mutation authority
through evidence, explicit policy, validation, and recoverability.

## Assumptions and Evidence Gaps

- The roadmap sequences capabilities by safety dependency rather than a promised
  calendar.
- Transactional recovery, signed distribution, OCI execution, and cloud
  scheduling are not current product guarantees.
- The value of distributed execution is unproven for the current user base.
- Aether installation and universal repository conformance remain external
  architecture work.

## Open Questions

- Which read-only workflows should be validated with real users before the first
  mutating milestone begins?
- Which distribution target provides the best evidence for macOS and Linux
  adoption?
- When does an operational need justify selecting an orchestrator rather than a
  local or provider-native batch runner?

## Validation

- Governing specification: `architecture-roadmap` version `1.1.0`.
- Now, next, later, and maybe horizons derive from [`VISION.md`](VISION.md),
  [`PILLARS.md`](PILLARS.md), [`ARCHITECTURE.md`](ARCHITECTURE.md), and
  [`DECISIONS.md`](DECISIONS.md).
- Detailed release work remains ordered by safety and dependency rather than
  dates.
- Deferred platform capabilities are not represented as shipped behavior.
