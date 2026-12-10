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
affected_contracts: [optiflow.media-backend-request.v1, optiflow.media-backend-plan.v1, optiflow.media-geometry-request.v1, optiflow.media-geometry-plan.v1, optiflow.media-preview-request.v1, optiflow.media-preview-plan.v1, optiflow.media-preview-receipt.v1]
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
