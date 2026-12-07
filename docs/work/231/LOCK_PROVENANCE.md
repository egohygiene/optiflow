# SVG candidate dependency and provider provenance

This is a source-preparation record for [#231](https://github.com/egohygiene/optiflow/issues/231),
recorded on 2026-12-07. It is not executed dependency, tool or native qualification.

## Rust parser lockfile

The direct parser requirements are `roxmltree = "=0.21.1"` and
`svgtypes = "=0.16.1"`. The added package blocks come verbatim from
[Identity Cargo.lock at d837acae77943019694944f65a53ee92a5884b70](https://github.com/egohygiene/identity/blob/d837acae77943019694944f65a53ee92a5884b70/Cargo.lock).
The root Optiflow package adds the two direct dependency names. No checksum is
computed or invented here; no Cargo resolver was run.

| Added package | Version | Recorded registry checksum |
| --- | --- | --- |
| roxmltree | 0.21.1 | `f1964b10c76125c36f8afe190065a4bf9a87bf324842c05701330bba9f1cacbb` |
| svgtypes | 0.16.1 | `695b5790b3131dafa99b3bbfd25a216edb3d216dad9ca208d4657bfb8f2abc3d` |
| kurbo | 0.13.1 | `4b60dfc32f652b926df6192e55525b16d186c69d47876c3ead4da5cc9f8450e2` |
| siphasher | 1.0.3 | `8ee5873ec9cce0195efcb7a4e9507a04cd49aec9c83d0389df45b1ef7ba2e649` |
| euclid | 0.22.14 | `f1a05365e3b1c6d1650318537c7460c6923f1abdd272ad6842baa2b509957a06` |
| polycool | 0.4.0 | `50596ddc09eb5ad5f75cacd40209568e66df71baf86e1499a0e99c4cff12a5a6` |

Closure: roxmltree uses memchr; svgtypes uses kurbo and siphasher; kurbo uses
arrayvec, euclid, polycool and smallvec; euclid uses num-traits, whose build
dependency is autocfg; polycool uses arrayvec. Optiflow's pre-change lockfile at
[349706699c887f2b0195d063106ed8eacb5f5f2d](https://github.com/egohygiene/optiflow/blob/349706699c887f2b0195d063106ed8eacb5f5f2d/Cargo.lock)
already has byte-identical memchr 2.8.3, arrayvec 0.7.8, smallvec 1.15.2,
num-traits 0.2.19 and autocfg 1.5.1 blocks. No alternate versions or sibling
source dependency are added.

The inspected roxmltree package declares Rust 1.60; svgtypes/kurbo declare Rust
1.85, within Optiflow's declared Rust 1.89 minimum. These declarations and the
lockfile comparison do not replace compilation at that minimum. Parser
licenses are MIT OR Apache-2.0; preserve the chosen license obligations when
redistributing dependencies.

**Manual lockfile assembly:** this candidate is not described as
Cargo-generated or resolver-verified. `cargo metadata --locked`,
`cargo check --locked` and the actual dependency/license audit are pending.

## SVGO

Selected upstream: SVGO 4.0.0,
[commit 71e1f05a7efdb667ff61df53f621e8f3e48076fc](https://github.com/svg/svgo/tree/71e1f05a7efdb667ff61df53f621e8f3e48076fc).
Its package manifest declares MIT and Node >=16. The profile requires a
separately prepared Node >=16 runtime with exact operator-declared version
output and byte identity; 22.16.0 is the request example, not a global fixed
runtime version. It exports the built
`dist/svgo.browser.js` artifact. The
[Rollup recipe](https://github.com/svg/svgo/blob/71e1f05a7efdb667ff61df53f621e8f3e48076fc/rollup.config.js)
bundles browser dependencies; the Node-specific output leaves external
dependencies and is not the selected input. The browser API exports
`VERSION` and `optimize`.

The operator separately prepares the exact published package or a reviewed
reproducible build and retains its package/archive provenance. Optiflow does not
run npm, install dependencies or contact the registry. The complete browser
bundle is observed and copied as `svgo.mjs` into a private invocation directory,
alongside the fixed Optiflow-owned driver/configuration. It does not perform
ambient project configuration or package discovery.

The Node executable identity/version, bundle bytes, driver/configuration and
fixed invocation recipe are separately bound. A matching supplied digest
demonstrates agreement with the operator's declaration; it does not prove the
bytes came from an official release. No official package-integrity value was
observed or asserted in this session. If redistributing the provider bundle,
retain its license and applicable bundled-dependency notices; this change
ships no SVGO/Node binary or bundle.

## Independent renderer

Selected upstream: resvg CLI 0.45.1,
[commit 1b6c2fddbcbeffa8135df4323b02aaae84890907](https://github.com/linebender/resvg/tree/1b6c2fddbcbeffa8135df4323b02aaae84890907).
The inspected CLI prints exactly `0.45.1\n` for `--version` and supports
SVG stdin, PNG stdout (`- -c`), explicit width/DPI/language/rendering hints and
`--skip-system-fonts`. Its license is Apache-2.0 OR MIT. It is independent of
SVGO; core-owned PNG decoding and comparison do not trust an optimizer verdict.

[Release 213026041](https://github.com/linebender/resvg/releases/tag/v0.45.1)
lists Linux x86_64, macOS x86_64 and Windows x64 CLI assets. The observed GitHub
asset metadata has `digest: null`; no official checksum is invented. There is
no listed native macOS ARM64 asset in that release. A separately prepared native
source build from the pinned revision and its Cargo.lock is an option, not
executed qualification or a claim of prebuilt availability.

The renderer executable is byte-observed before/after use. Operator-declared
expected hashes, observed hashes, upstream metadata and native results are
distinct evidence. Optiflow performs no automatic renderer download/install.

## Scope and unresolved evidence

The original script intake is independently identified as AGPL-3.0-or-later.
No intake script or configuration is copied, translated or relicensed here.
Selected third-party tools/parsers have their own licenses. Logo/artwork,
attribution and trademark rights are unaffected.

All new build, parser/provider execution, pixel comparison, interruption and
native-platform results remain **NOT RUN** until the validation ledger records
real results at an exact integrated source revision. Existing qualification
does not cover this diff.
