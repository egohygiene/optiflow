---
schema: egohygiene.architecture-decision/v1
id: ADR-0006
title: Bound source-preserving SVG candidates to explicit optimizer and validation profiles
status: proposed
date: '2026-12-07'
decision_scope: repository
owners:
- egohygiene/optiflow
visibility: public
approval: null
issue: https://github.com/egohygiene/optiflow/issues/231
pull_request: https://github.com/egohygiene/optiflow/pull/242
implementation_status: in_progress
evidence:
- type: issue
  url: https://github.com/egohygiene/optiflow/issues/231
  description: Optional SVG optimization intake, original-preservation and independent validation requirements.
- type: documentation
  url: https://github.com/svg/svgo/blob/71e1f05a7efdb667ff61df53f621e8f3e48076fc/rollup.config.js
  description: SVGO 4.0.0 browser build bundles its dependencies, unlike its Node-specific build.
- type: documentation
  url: https://github.com/linebender/resvg/blob/1b6c2fddbcbeffa8135df4323b02aaae84890907/crates/resvg/src/main.rs
  description: Inspected resvg 0.45.1 CLI version, stdin/stdout, viewport and font options; not an executed test.
related:
- ADR-0002
supersedes: []
superseded_by: []
affected_repositories:
- egohygiene/optiflow
affected_contracts:
- optiflow.svg-candidate-request.v1
- optiflow.svg-candidate-plan.v1
- optiflow.svg-candidate-evidence.v1
- optiflow.svg-candidate-artifact-set.v1
exceptions: []
---

# ADR-0006: Bound source-preserving SVG candidates to explicit optimizer and validation profiles

## Context

Optiflow inventories SVG files but its existing PNG candidate protocol is
format-specific. The #231 intake requests a separately selected SVG optimizer,
source preservation, independent validation and truthful capability reporting.
The intake scripts are AGPL-3.0-or-later; this implementation is independent and
does not copy or translate their code. Artwork and trademark permissions remain
separate from tool licensing.

Existing OFD-0011 separates declaration, operator trust and core acceptance;
OFD-0016 and ADR-0002 separate candidate publication from source replacement.
The legacy decisions retain their recorded dispositions. This proposal adds no
human approval or native/release qualification to them.

## Decision

Add an optional, source-preserving static-vector candidate profile. Select
SVGO 4.0.0's complete browser bundle and an explicitly selected Node >=16 executable,
observe their bytes and versions, and invoke an Optiflow-owned fixed driver
through the existing bounded direct subprocess runner. The initial profile
uses `plugins: []`, single-pass compact serialization and no numeric precision
override. It does not discover project configuration, custom plugins, modules
or providers, and performs no installation or network acquisition.

Independently parse XML and SVG geometry through pinned Rust parsers. Refuse
unsupported active/resource-dependent content and preserve the declared
semantic structure, IDs/references, viewport, accessibility and required
metadata. A separately selected, byte-observed resvg 0.45.1 CLI renders source
and candidate at the profile's fixed viewports. Host-owned bounded PNG decoding
and exact RGBA comparison determine the recorded result. Missing validation,
changed inputs/tools, nonbenefit and disagreement refuse candidate commitment.

Plan and production bind source, configuration and provider identities.
Publish successful candidates only into separately sealed SVG artifact sets,
with a confirmation bound to the marker written after rename and successful
parent-directory synchronization,
reusing existing private-state, no-follow, no-replace and recovery primitives.
PNG/video schemas and the original file retain their meanings and bytes.
Neither a plan nor a committed candidate grants replacement, disposal,
publication-to-a-service or release authority.

## Alternatives considered and rejected

- Unpinned `npx svgo`, normal CLI configuration discovery or arbitrary plugin
  files: introduces ambient executable/configuration authority and automatic
  acquisition.
- The SVGO Node bundle without its complete dependency closure: leaves runtime
  module lookup outside the observed artifact. The browser bundle is the
  explicitly selected dependency-contained input.
- Default SVGO presets or geometry-changing plugins in the initial profile:
  require a broader preservation profile and evidence. Compact serialization
  is deliberately limited; already compact inputs can have no benefit.
- Smaller-byte-count acceptance alone: cannot establish valid SVG, metadata
  preservation or even bounded rendered agreement.
- Hand-written XML/path parsing or an imported sibling pipeline: duplicates
  validation/orchestration and weakens the independent boundary.
- Automatic original replacement: exceeds the source-preserving candidate
  scope and retained native/transaction gates.

## Consequences and tradeoffs

A limited subset can be reviewed without altering originals. Strict profiles
will reject otherwise valid SVGs, including content needing text/fonts, styles,
images or external resources. Exact pixel agreement is specific to the declared
renderer and viewports; it is not universal browser or perceptual equivalence.

The Node executable, SVGO bundle and renderer are separately prepared optional
providers. Their observed hashes establish byte identity, not publisher
authenticity. An operator-supplied hash is not an observed official release
checksum. The bounded runner is not an OS sandbox; full provider RSS, all
temporary writes, dynamic system-library identities and hostile concurrent
path-swap elimination remain outside its guarantees.

The parser lockfile addition is manually assembled from an immutable existing
Identity lockfile. Its provenance and pending Cargo verification are explicit.
No authored test, source inclusion or merge turns a platform matrix cell green.

## Implementation and evidence links

- [SVG candidate protocol](../svg-candidates.md)
- [Validation and qualification ledger](../work/231/VALIDATION.md)
- [Dependency and provider provenance](../work/231/LOCK_PROVENANCE.md)
- Implementation: `src/svg_candidate.rs` and `src/svg_candidate/`

Current implementation and tests are review material. The execution environment
was unavailable; new Cargo, provider, renderer, native and recovery checks have
not run. The validation ledger owns later exact-source results.

## Replacement or exit strategy

Disable the optional profile or retain its historical artifact sets without
rewriting them. A broader optimizer, renderer change, relaxed tolerances,
additional content/resource support or source promotion needs a separately
named reviewed profile/contract and fresh evidence. Existing sources and prior
PNG/video artifacts remain usable independently.

## Follow-up work

Run the authored positive/negative controls against the exact integrated source
and actual optional providers. Record native platform and artifact/recovery
evidence before claiming qualification. Keep #231 and existing native/final-audit
owners open until their actual acceptance conditions are met. Human decision
disposition remains separate.
