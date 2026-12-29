# Optiflow: roadmap to completion

## Where the product stands

The published **v0.1.1** release is a usable, read-only inventory and exact-duplicate
review tool on Linux x86_64, macOS Intel, and macOS Apple Silicon. Its independently
verified release source is
[b82599a](https://github.com/egohygiene/optiflow/tree/b82599a2231e997d42fd9f26f4b59587f4ae14cf).
It can inspect a collection, retain SQLite analysis, prove byte-identical duplicate
groups, and produce review plans. It does not optimize or replace your videos.

Development source contains additional transaction, image/video candidate,
geometry, short-preview, comparison, and advisory interfaces. Source presence is
not a release qualification. In particular, native MP4 candidate/preview execution
currently requires the Linux systemd/cgroup/tmpfs guard and the exact FFmpeg and
ffprobe 8.0.1 profile. A normal Homebrew FFmpeg installation on a Mac does not
satisfy that execution contract.

Optiflow has **zero open repository issues because unfinished work was consolidated
into [Flow #88](https://github.com/egohygiene/flow/issues/88)**. That is a tracking
change, not completion or a waiver. This document orders the remaining work; it
does not replace the retained acceptance criteria, comments, evidence requirements,
or cross-repository dependencies in that issue and its
[immutable source intake](https://github.com/egohygiene/flow/blob/cdd01b9b4f3afc065c2f68ae8c13b552f6ac62a8/docs/work/88/source-intake-20261215/index.json).

The three hardening PRs #281–283, the local benchmark #284 and the dependency
updates through #277 are merged at [22892ec](https://github.com/egohygiene/optiflow/commit/22892ecc1ee48adad0862b7774cf454f9620e01b).
The six #257 completion criteria still require the evidence in the
[verification guide](work/257/LOCAL-VERIFICATION-20261216.md).

## Capture a local build and test run

From a clean clone on Linux or macOS with Node 18+ and the repository Rust
toolchain, run `task media:verify:evidence` or `node scripts/verify-media-source.mjs`.
The existing `task media:verify:source` remains available for development.
The evidence command records Git revision and status before and after, host
and toolchain, locked build, Rust test counts and benchmark self-tests.
It requires named controls including the AAC priming and long-window cases
from #289 and comparison cancellation. Missing, empty, ignored and truncated
test results fail. Cargo can fetch missing locked dependencies.

Each run gets a new private directory under `$XDG_CACHE_HOME/optiflow/source-checks`
or the checkout's `.cache/optiflow/source-checks`. Keep logs private as they
can contain local paths. Inspect `result.json` and the named stdout/stderr logs
after failure. An interrupted run without a result is incomplete.
Source checks establish no native #257 criterion. For the separate long input,
`task bench:seek` generates the marked fixture added in #288.

## Execution order and exit criteria

| Stage | Work | Finish when |
| --- | --- | --- |
| 0. First local trial | Use the pinned v0.1.1 binary with the [synthetic video pack](../examples/benchmark-videos/README.md). Run fresh-state/reused-state scans and duplicate review plans. | Inputs retain their hashes and metadata, all five files are accounted for, the one expected independent duplicate pair is proved, and complete JSON reports and timings are retained. This is a smoke benchmark, not release or optimizer qualification. |
| 1. Establish a buildable development checkpoint | Build the merged media and dependency changes together. Resolve actual compiler, lockfile, SQLite persistence/integer-boundary, native-fixture, and corpus-drift findings retained under #137/#136/#95. Check the updated dependencies against the same controls. | The exact checkpoint builds with the documented Rust minimum, targeted controls and contract checks pass locally, and failures have fixes with reproducible evidence. No paid hosted CI is needed. |
| 2. Finish media candidates and previews | Complete #257 and the inherited #146/#256 media scope: geometry, bounded preview/comparison, source preservation, artifact joins, cancellation, resource limits, software profiles, and explicitly selected hardware paths. Retain independent validation rules for PNG, SVG, FFV1/Matroska, and lossy MP4. | All six #257 criteria have actual build/test/native evidence; each admitted profile has its own source/candidate integrity and quality evidence. Unsupported providers/formats/platforms refuse honestly. |
| 3. Qualify Mac and filesystem recovery | Finish #111 and the relevant #93 qualification: cross-volume ACL/properties, same-volume/cross-volume finalization parity, synchronization/collision behavior, crash/persistence/reconnect, disposable APFS and a second filesystem. A Mac native media resource adapter is a separate prerequisite from the filesystem backend. | Native results bind platform, filesystem, provider, source checkpoint, and exact artifacts. Simulated failures and mounted images are labeled separately from real external-drive and physical-disconnect evidence. |
| 4. Finish replacement and low-space processing | Finish #95 validated lossless-PNG replacement, then #121 recursively bounded processing: one candidate at a time, reservations/capacity, explicit discard authorization, exact original revalidation, commit/recovery/resume, and finalization. | The qualified transaction engine preserves the original until the authorized commit boundary; crashes and full-disk cases recover correctly. Logical potential and physically recovered space are measured separately. No duplicate or quality score grants disposal permission. |
| 5. Complete Flow contracts and advisory behavior | Finish #115's released Relay naming/producer contract; #135's inherited capability and optional #133 advisory scope; qualified provider pins and Flow #73/#74 duplicate/PNG consumers. Reconcile #146 video/artifact handoffs with Aniflow and Renderflow. | Standalone and suite configuration drive the same checked contracts. Producer release identities actually exist; offline/unavailable optional AI degrades explicitly; advice cannot bypass native validation, review, or apply boundaries. |
| 6. Run the joint Flow suite audit | Honor the planned end-of-suite review: retained #60/#61 decisions and final audit, #65 deterministic failure/media/filesystem corpus, #136 dependency/corpus locks, #137 compiler/native failures; cleanup, refactor, README/docs/Task and Identity compliance. | Every retained source requirement is mapped to verified evidence or an explicitly accepted decision. User/native/manual checks are performed in the final joint session rather than silently marked done now. |
| 7. Publish qualified installation paths | Finish #93/#95/#135 release scope: actual compatibility matrix, native install/upgrade/uninstall, Homebrew packaging, immutable tag/GitHub release assets, SHA-256 checksums, SBOM, dependency notices, provenance/signatures, and rollback. Reconcile historical v0.2/v0.3 milestones explicitly before choosing the release version. | Each green matrix cell has native evidence and an independently verified downloadable artifact. Homebrew installation of the intended release works on supported Macs. Windows/other distributions have either real qualification or an honest unavailable/deferred state. Publish with the other Flow tools after the shared final audit. |

### The next three concrete implementation pushes

1. **Compile and reconcile the merged media checkpoint.** Build the exact source, and fix actual failures without
   widening provider permissions or weakening bounds.
2. **Close #257 with measured native evidence.** Exercise crop, cover, contain,
   and stretch; first/middle/later windows (including a genuinely long source);
   transformed-reference comparison; audio/timing; corrupted/changed artifacts;
   cancellation and capacity/time/memory failures. Record all six original
   criteria individually. The two-second smoke clips cannot establish long-seek,
   quality calibration, hardware, or resource-guard safety.
3. **Implement and qualify the Mac execution gap.** Preserve the existing Linux
   guard; specify the Mac resource enforcement contract and supported software
   profile, then collect native Mac evidence. Qualify filesystem transactions
   under #111/#93 separately. A successful scan on Mac is not proof that native
   previews, replacements, or all optimization paths work there.

These are implementation/evidence stages inside the existing owner, not new
duplicates of its issues. Linux work, source fixes, and contract tests can move
before the user session. Native Mac/APFS, real storage-disconnect checks, creative
review, and release acceptance remain in the final joint qualification work.

## Scope retained from the original issue queue

| Retained issue | Remaining scope to carry through completion |
| --- | --- |
| [#93](https://github.com/egohygiene/optiflow/issues/93) | Exact-duplicate release qualification; disposable/external volumes; quarantine/restore/finalization; honest space accounting; recovery and independent release/install evidence. |
| [#95](https://github.com/egohygiene/optiflow/issues/95) | Lossless-PNG replacement with exact pixel/metadata validation, strict measured reduction, current source/candidate/provider/transaction identity joins, capacity and recovery, SQLite/persistence findings, and qualified release. |
| [#111](https://github.com/egohygiene/optiflow/issues/111) | Native macOS/APFS transaction backend and qualification, cross-volume properties/ACLs, synchronization/finalization parity, disposable media and actual failure/reconnect coverage. |
| [#115](https://github.com/egohygiene/optiflow/issues/115) | Released Relay product-name/producer contract dependency and exact adoption; no invented upstream publication or binary/profile rename. |
| [#121](https://github.com/egohygiene/optiflow/issues/121) | Serial, recursively bounded low-space workflow on the qualified transaction engine, explicit discard boundary, source preservation and resumable recovery. |
| [#135](https://github.com/egohygiene/optiflow/issues/135) | Umbrella inherited roadmap, capability matrix, optional advisory/evaluation behavior, native qualification and distribution. All attached original scope survives consolidation. |
| [#146](https://github.com/egohygiene/optiflow/issues/146) | Video candidate/batch workflow; constrained FFV1/Matroska and separate lossy MP4 contracts; broader formats require their own selected provider and validator; suite/artifact handoffs. |
| [#256](https://github.com/egohygiene/optiflow/issues/256) | Explicit hardware backend/container/component/alignment contracts, software fallback selected up front, corruption/perceptual calibration and native evidence; optional Android does not gate ordinary exports. |
| [#257](https://github.com/egohygiene/optiflow/issues/257) | Crop/cover/contain/stretch, short bounded preview and transformed-reference comparison, full retained criteria and native evidence. Draft code and synthetic structure checks are not completion. |

Older #60/#61/#65/#133/#136/#137 scope and shared Flow #71/#73/#74 dependencies
remain under Flow #88. Do not close them by counting a draft PR or a transferred
checkbox as completed behavior.

## What you can try on your Mac now

Follow the [benchmark quickstart](../examples/benchmark-videos/README.md#mac-quickstart).
It builds the known v0.1.1 read-only source into this checkout's .cache, creates
five synthetic MP4 inputs with one intentional duplicate, and saves scan/plan
evidence and timings locally. Dependencies come through Homebrew; this does not
claim an Optiflow Homebrew formula is already published.

The benchmark generates no creative-quality scores, savings promises, or release
certificates. Its standard 720p profile is a more useful throughput sample than
the tiny smoke profile, but both are synthetic and neither predicts performance
on a full real-world library. No personal video is required for the first trial.
