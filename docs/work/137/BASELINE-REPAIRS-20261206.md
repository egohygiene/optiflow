# Baseline compiler and corpus repairs — December 6, 2026

The unchanged e009dba5 baseline failed actual selected compiler/tests in
[run 47639489000](https://github.com/egohygiene/optiflow/actions/runs/47639489000).
These repairs are separate from the ten existing dependency updates and the
Chrono timestamp replacement. Existing native/operator, provider/media,
publication and Flow final-pass gates remain in force.

## Source boundaries

Darwin file modes are checked for representation before any ownership/mode
mutation. Linux-only replacement writers, coordinator/discovery/budget helpers
and sandbox readers compile in their existing target scope. Public validation,
read-only status and exact non-Linux refusal paths remain available.

Compiler-generated cleanup was imported with full Git identities from actual
Clippy/Rustfmt output, reviewed for short-circuit order and bounded-chunk
semantics, and repaired where newer Clippy suggestions exceeded Rust 1.89.
No lint allowances, validators or resource budgets were weakened.

Synthetic explanation records now use the schema-defined zero-media status,
name their partial coverage dimension and use a dotted publisher identifier.
Private test directories are created below canonical temp parents; production
no-follow handling is unchanged.

## Actual corpus handoff and source generation

The isolated recovery selector passed under Cargo but the bounded direct
binary failed before test work because its runtime CARGO_BIN_EXE_optiflow
binding was absent. The harness now obtains the distinct regular product
executable from actual Cargo JSON and passes that exact path. Missing or
ambiguous artifacts fail closed; no PATH or target-directory guess is used.

[Run 47642774059](https://github.com/egohygiene/optiflow/actions/runs/47642774059)
passed 27 source-helper regressions and all 32 bounded PR corpus executions.
The existing generator emitted the reviewed index, which was imported with
matching Git identity and read back. Only the generator and two discovery/state
proof-source digests changed. Every case ID, recipe, payload, expected outcome
and root-lock digest stayed unchanged. This is source binding evidence, not
permission to rebaseline expected outcomes.

## Darwin process-group cleanup

[Native diagnosis 47641753261](https://github.com/egohygiene/optiflow/actions/runs/47641753261)
confirmed Darwin 25.6 arm64 behavior: an owned unreaped zombie-only group
returns EPERM; an exited leader with a live descendant and a live control
still signal successfully.

The macOS-only fallback keeps the owned leader unreaped, confirms its exit
with fresh NOWAIT observations before and after a bounded fixed /bin/ps
snapshot, and requires that leader plus every matching group member to be a
recognized zombie. It uses the existing legacy subprocess backend to avoid
recursive cleanup, clears inherited environment, fixes locale/cwd/argv, and
caps observation by both two seconds and the original remaining deadline.

EPERM alone is never success. Missing, contradictory, live, unknown,
malformed, truncated, timed-out, diagnostic or nonzero observations and lost
wait ownership fail closed. Ownership is rechecked even when the observer fails;
that check takes priority over the observation error. No signal is sent after reap. The snapshot is not
an atomic OS sandbox or escaped-descendant proof. Portable negative controls
and real native zombie/live/lost-ownership tests accompany the helper.

Canonical formatting and final committed-source MSRV, Linux/macOS strict
Clippy/all-target tests, isolated fuzz compilation and bounded corpus results
are recorded separately in the pull request. Earlier failures and generation
receipts are not substituted for those final checks. Temporary public probes
have read-only permissions, no cache/artifact uploads, and are retired by
ordinary forward commits; maintained CI guards/settings remain unchanged.
