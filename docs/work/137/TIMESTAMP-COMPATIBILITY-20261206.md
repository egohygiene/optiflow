# Timestamp compatibility repair — December 6, 2026

RUSTSEC-2026-0543 marks every Chrono version unmaintained. This separate
repair replaces Optiflow's direct Chrono dependency without adding an advisory
ignore or narrowing the dependency-policy scope.

The existing owners use timestamps only as stored strings: 29 production
UTC-clock emissions and four validity checks. A private `timestamp` module
keeps those roles. It does not introduce calendar arithmetic, timestamp
normalization, expiry decisions or new mutation authority.

## Actual old/new comparison

[Bounded Rust 1.89 probe 47641169438](https://github.com/egohygiene/optiflow/actions/runs/47641169438)
generated an isolated Cargo lock with exact Chrono 0.4.45 and Time 0.3.55.
Actual metadata confirmed Time's Rust 1.88 minimum and MIT OR Apache-2.0
license. Five adapter tests, 27,750 parser comparisons and 57,498 fixed-instant
formatter comparisons passed with zero mismatches. Canonical Rustfmt 1.85
accepted the exact adapter bytes.

The reviewed adapter is Git blob
`43d7e9ee9a1bf53a1184852b28777b74b82edec5`, SHA-256
`5ee55df35651ce60faa3ce2c2eb963f953d1f36d0c4fd2481d811a03367d6aae`.
The temporary old-library comparison is not retained as a product development
dependency. Its helper was retired by an ordinary forward commit.

UTC output retains `+00:00` and the previous zero/three/six/nine fractional
digit choices. The validity predicate preserves the stored-record grammar,
including lowercase t/z, one ASCII date/time space, arbitrary ASCII fractional
widths, Unicode minus offsets and legacy second-60 acceptance at any otherwise
valid local date/time. Time's broader default RFC3339 parser is not used.

The validity domain remains exactly four unsigned ASCII year digits and
calendar-valid dates. Current-clock formatting is bounded by Time's supported
years -9999 through 9999; the old Chrono emitter supported a wider calendar
range. Fixed-instant comparisons cover their shared range, including negative
years and year zero. This repair does not claim emitter equivalence outside
that range or real leap-second-date validation.

## Product source and remaining qualification

The private adapter replaces all 29 production emissions and four owner
predicates. One synthetic interruption event uses a fixed timestamp instead of
exporting the private adapter to integration tests. Eight owner-level tests
check retained legacy strings, byte-preserving candidate readback, recomputed
approval identities and refusal before mutation authority.

[Actual Cargo 1.89 source generation 47643304612](https://github.com/egohygiene/optiflow/actions/runs/47643304612)
updated the root and isolated fuzz locks and passed both locked metadata
commands. Both graphs contain exact Time 0.3.55 and no Chrono. Every retained
existing package version/source/checksum stayed unchanged. Added packages are
Time, time-core, time-macros, deranged, num-conv and powerfmt; Chrono-only
timezone dependencies were removed.

| Actual source | SHA-256 |
| --- | --- |
| Root Cargo.lock | `304f6dff142d668fdb9e553bf6b37f0519873c8d5300295f06a23cb608ccf1ca` |
| Isolated fuzz Cargo.lock | `8588dbb0209c454dcd700c8565f757d834f352380f95e6d85a2d02f39a9e165f` |

Exact emitted bytes were imported with matching full Git identities and read
back. The existing generator refreshed only reviewed proof/generator/lock
bindings; recipes, payloads and expected outcomes remained unchanged. No
lock/checksum was guessed.

Final committed product compiler, owner-test and dependency-policy results
remain separate from source generation and are recorded in the pull request
after those checks actually run.

This repair is reviewed separately from baseline platform/harness repairs and
the ten Dependabot updates. Existing hosted-CI guards, native acceptance,
provider/media execution, publication and Flow final-pass gates remain in
place. Bounded source/compatibility probes do not establish those outcomes.
