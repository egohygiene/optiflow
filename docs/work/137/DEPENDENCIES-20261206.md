# Reviewed dependency integration — December 6, 2026

This source candidate integrates the ten existing Dependabot requests
#226–#230, #232 and #234–#237 above main
`e009dba5a1b67b44ecb4f13e680de3d6179c3d7a`.
The original bot heads remain merge parents in three reviewable groups:
runtime dependencies, Proptest, then workflow/dependency-policy tools.
It adds no SVGO feature, runtime role, publication or source-media authority.

## Actual Cargo source generation

[Initial dependency probe 47638320782](https://github.com/egohygiene/optiflow/actions/runs/47638320782)
generated the runtime and separate Proptest snapshots with actual Cargo 1.89.
The initial selected comparison later failed baseline platform/fixture defects
and Chrono's unmaintained advisory; those failures remain in the pull request.

Separate baseline repairs (#239) and the private timestamp adapter (#240)
provide the source prerequisites for this reconciliation. [Combined graph
generation 47648945352](https://github.com/egohygiene/optiflow/actions/runs/47648945352)
checked exact timestamp source `74cc571611397c1fd83d872222b637517d2dea53`,
selected only the approved three manifest constraints and targeted package
versions, and used Cargo 1.89 for both root and isolated fuzz locks. Both
canonical locked metadata commands passed; neither graph contains Chrono.

| Reconciled actual source | SHA-256 |
| --- | --- |
| Root lock | `9b7a95ec1908b324151a57cb9806d9b889843008a1a3e382fff7dd1a0166f7fd` |
| Isolated fuzz lock | `8f681539b8da45c0e983fc39eefc82c4d9d5199d4542dd7952330d510c108eb7` |

Exact emitted bytes were imported and read back with matching full Git object
identities. Compared with the original dependency candidate, every retained
package record is byte-identical except Optiflow's Chrono-to-Time dependency
line; the six reviewed Time-family records replace eleven Chrono-only records.
Compared with the timestamp prerequisite, only the approved dependency updates
change the graph. No lock or package checksum was guessed.

The existing lock-only corpus helper refreshed only `cargo_lock_sha256`
relative to the timestamp prerequisite. All source proof bindings, recipes,
payloads and expected outcomes stayed unchanged. No Proptest enters the
isolated fuzz graph. Graph authoring is separate from runtime qualification.

Selected versions are jsonschema 0.61.2, rusqlite 0.42.0, crc32fast 1.5.5 and
uuid 1.29.2, plus root-only Proptest 1.12.0. Product/fuzz Rust 1.89 remains
required; canonical formatting remains Rustfmt 1.85.0. jsonschema retains
`default-features = false` and rusqlite retains bundled SQLite. The actual
graph selects libsqlite3-sys 0.40.0. Proptest's rand/BitSet changes and added
transitives require actual compiler/property-test qualification, not assumed
compatibility from its version number.

## Policy and action scope

The five action targets are immutable reviewed upstream commits. Both uv
consumers now use the same commit rather than a floating documentation tag.
Stale action-version comments are corrected.

cargo-deny changes from 0.20.2 to 0.22.2. Its newer default narrows the
unmaintained-advisory scope, so `unmaintained = "all"` explicitly preserves
the preceding policy. License allowlists, advisory ignores, source restrictions
and both Rust 1.89 action overrides remain unchanged.

The selected product binaries remain Cosign 3.0.6, TruffleHog 3.97.4 and uv
0.11.33 with uv caching disabled. An installer/action update is not described
as an upgrade of those explicit binaries. No release workflow is dispatched.

## Qualification boundary

The initial probe also passed the exact e009 baseline's Linux Rust-1.89 locked metadata
and all-target/all-feature compiler check. That is baseline evidence only;
Cargo generation and metadata do not compile or qualify this new graph.
Final committed candidate results are recorded in the pull request after
separately authorized bounded Linux/macOS probes.

The maintained hosted-CI guards, settings, timeouts, publication authority and
existing artifact policies are unchanged. Temporary probes remain unmerged,
use standard public runners without cache/artifact uploads, and are retired by
ordinary forward commits. They do not claim complete canonical CI, performance,
full fuzz/stress, native APFS/physical-volume, provider/model/media, release,
signing or flow final-pass qualification. Existing owner gates remain open.

## Frozen runtime follow-on

After #238, the existing bot requests advanced to rusqlite 0.43.0 (#227),
crc32fast 1.5.6 (#228) and uuid 1.29.3 (#230). This follow-on freezes those
three versions. Rust 1.89, existing features/licenses and bundled SQLite stay
within the reviewed contracts; rusqlite's libsqlite3-sys 0.40.0 is unchanged.
Its empty-SQL rejection and optional API fixes do not alter the reviewed
state/journal call sites.

[Actual Cargo 1.89 generation 47651236384](https://github.com/egohygiene/optiflow/actions/runs/47651236384)
emitted both locks from qualified main `3f1fe7d0`, checked selected versions,
declared MSRVs/licenses and both locked metadata commands, and refreshed only
the corpus root-lock binding. Exact emitted Git identities were read back.

| Follow-on lock | SHA-256 |
| --- | --- |
| Root | `7dbc87e733cce65ea0315a72e77bce4a3ff98e76dd76f6a6bc541dd76d5231ed` |
| Isolated fuzz | `38a811e9d00a59e111a5016065aa8b410dca73ffbddd736e05fd101f30bb0362` |

Only the three selected package versions change. Cargo also resolves unchanged
tempfile 3.27.0 to getrandom 0.3.4 in the root graph, matching the existing fuzz
edge; both getrandom versions remain. Its [immutable manifest](https://github.com/Stebalien/tempfile/blob/5c8fa12eb584931b4f1bccfde87eb72fbfa7dc61/Cargo.toml#L27)
permits `>=0.3.0, <0.5`. This is recorded actual Cargo resolution, not a
manual lock edit. Recipes, payloads and expected corpus outcomes stay unchanged.

Final-source results belong to the pull request. The selected native stable
jobs also run a separate temporary CRC public-API control against an independent
IEEE reference and known vector, binding its selected version/checksum to both
candidate locks. This checks the host-selected implementation, not every
private kernel. Existing qualification and acceptance boundaries above apply.
