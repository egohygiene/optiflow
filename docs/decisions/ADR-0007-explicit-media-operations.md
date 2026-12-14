---
schema: egohygiene.architecture-decision/v1
id: ADR-0007
title: Separate explicit media preparation and previews from optimization authority
status: proposed
date: '2026-12-09'
decision_scope: repository
owners: [egohygiene/optiflow]
visibility: public
approval: null
issue: https://github.com/egohygiene/optiflow/issues/256
pull_request: null
implementation_status: in_progress
evidence:
- type: issue
  url: https://github.com/egohygiene/optiflow/issues/256
  description: Exact limited Termux observation and independently qualified backend stages.
related: [ADR-0002]
supersedes: []
superseded_by: []
affected_repositories: [egohygiene/optiflow]
affected_contracts: [optiflow.media-backend-request.v1, optiflow.media-backend-plan.v1, optiflow.media-geometry-request.v1, optiflow.media-geometry-plan.v1, optiflow.media-preview-request.v1, optiflow.media-preview-plan.v1, optiflow.media-preview-receipt.v1, optiflow.media-preview-comparison-request.v1, optiflow.media-preview-comparison-plan.v1, optiflow.media-preview-comparison-evidence.v1, optiflow.media-preview-comparison-receipt.v1]
exceptions: []
---

# ADR-0007: Explicit media preparation and previews

## Context

Issues256/257 request explicit backend selection and deliberate reframing.
These are source-preserving lossy media actions, separate from unchanged
inventory, lossless optimization and mutation authority. A compiled encoder
name or successful process does not qualify its container or visual output.

## Proposed decision

Keep finite typed requests and direct argv under the existing owning media
process, resource, source observation and candidate publication boundaries.
Separate pure requested/effective preparation from explicit preview execution.
No shared crate, sibling dependency, arbitrary filter/command or default route
is introduced.

The first checkpoint prepares a software candidate or reports unavailable.
Hardware vocabulary and supplied record stages cannot enable an unqualified
runner. Software fallback is complete, same-size and explicitly selected
before invocation; after-invocation fallback and automatic retry are forbidden.

Any later geometry/preview profile must record effective source/crop/canvas
geometry, timing/audio/color effects and independent final-output observations.
It must not inherit old lossless or replacement authority. Full native, visual,
device/offline and release evidence remains separately owned.

## Consequences and validation

Current MP4/mutation contracts remain unchanged. New media preparation is
additive and grants no execution or release authority. Seven authored controls
are NOT RUN under the maintainer-deferred execution instruction. Source
integration does not accept this proposal or decide cross-repository ownership.

## Geometry checkpoint

The finite integer-ratio planner now records explicit crop/canvas/scale/padding,
anchor alignment and requested/scaling aspect factors. Unsupported square-pixel/
rotation/chroma domains refuse; aspect distortion and upscale are independent
permissions. Supplied geometry remains a declaration until native source binding.
Nine additional controls are authored, NOT RUN; this does not qualify preview
execution or accept this proposal.

## Bounded preview checkpoint

The additive guarded preview job uses the existing source/tool/resource session
and worker transport. It retains actual source/window/build/geometry, full
candidate decode and a distinct private receipt. Existing full-media/audio-copy/
mutation contracts keep their original meaning. The first native profile is
the existing closed Linux MP4 domain, with explicit AAC loss and zero-rebased
preview clocks; copied audio and other platforms refuse. Visual reference/
corruption calibration and production qualification remain unestablished.
Ten additional controls are authored, NOT RUN. No accepted shared package or
cross-repository placement is introduced.

## Transformed reference comparison continuation

A separate explicitly invoked comparison uses a retained private preview pin,
current original/codec/guard inputs, independent analysis worker and new finite
time/output/working/host-payload budgets. Only the helper, analysis budgets and
output root may differ; old candidate/production history is not rewritten.
The existing guarded worker gains fixed transformed-reference framehash and
source/candidate PNG decode jobs. No arbitrary argv/filter, new runner, network,
candidate encode, original mutation or automatic player launch is introduced.

Reference frame hashes preserve actual original timestamps. The shared full
decode parser checks the expected original window and independently observed
candidate raster/relative clock before pairing. Independent PNG byte inspection
checks structure, CRC, full decode, RGB8 geometry and retained identities.
Lossy pixel differences are review information, not a perceptual threshold or
quality approval. A bounded static HTML page references only adjacent selected
images; it contains no media paths, script, external resources or upload action.

A new immutable receipt-last private namespace preserves all observations and
refuses partial adoption, altered members/PNG/HTML/trace/plan or unknown entries.
Readback reports retained decode and current private bytes; original freshness
and a new native decode are not implied. Existing v1 preview flags remain false.
Actual reference/seek/color/audio/codec/corruption/host/resource and platform
qualification stay under256/135 and the final Flow88 sweep. Source controls are
authored, NOT RUN. Status remains proposed; approval stays null.
