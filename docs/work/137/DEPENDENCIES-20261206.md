# Reviewed dependency integration — December 6, 2026

This source candidate integrates the ten existing Dependabot requests
#226–#230, #232 and #234–#237 above main
`e009dba5a1b67b44ecb4f13e680de3d6179c3d7a`.
The original bot heads remain merge parents in three reviewable groups:
runtime dependencies, Proptest, then workflow/dependency-policy tools.
It adds no SVGO feature, runtime role, publication or source-media authority.

## Actual Cargo source generation

[Bounded public probe 47638320782](https://github.com/egohygiene/optiflow/actions/runs/47638320782)
used Cargo/Rust 1.89.0 on standard Linux with no artifact or cache upload.
It generated both isolated locks with targeted updates. Runtime snapshots
retained Proptest 1.11.0; a second phase selected Proptest 1.12.0. Fuzz does
not consume the root's dev dependency, and its second lock stayed identical.

| Source snapshot | SHA-256 |
| --- | --- |
| Runtime root lock | `932bc4c54e94189807080587fce96efa373ee2f3a71f381128f6aafeaf8eb116` |
| Final root lock | `bfc64f49264fd3bdaabb87d28dbdf2fa4b4921507f9db1bf3a04bff299c19f1d` |
| Isolated fuzz lock | `b9ba242a04f171e6fcef4b4d1d0ed0762031f82541237e1fea44b46864c7a818` |

Exact emitted bytes were imported as Git blobs and read back with matching
Cargo-probe Git object identities. No package checksum or dependency lock was
guessed or manually reconstructed. The existing lock-only corpus authoring
helper changed only `cargo_lock_sha256`; every other index byte was preserved.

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

The probe also passed the exact e009 baseline's Linux Rust-1.89 locked metadata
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
