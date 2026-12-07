# SVG candidate validation and qualification ledger

This ledger belongs to [Optiflow #231](https://github.com/egohygiene/optiflow/issues/231).
Source preparation is dated 2026-12-07. The execution environment was unavailable:
**all new executable checks and native/provider results are NOT RUN**.

Existing PNG/video/native/release evidence predates this SVG diff and does not
qualify it. Issue #135 and the existing suite/native/final-audit owners retain
their gates. No candidate result grants source replacement or original disposal.

## Exact-source engineering checks

Run against the final integrated candidate, not an earlier parent branch:

```sh
cargo metadata --locked --format-version 1 > /tmp/optiflow-svg-metadata.json
cargo check --all-targets --locked
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

The first command is specifically required because the parser lockfile was
manually assembled from an immutable existing lockfile. A later Cargo command
must not silently rewrite it; inspect any requested lock change. Do not describe
these commands as passed until their real results and exact source revision are
recorded. The temporary metadata file can contain host paths; it is not public
evidence and should not be committed or uploaded.

## Required focused controls

| Control | Required observation | Current evidence |
| --- | --- | --- |
| Ordinary static vectors | A smaller structurally preserved candidate with exact compared RGBA at all declared viewports | NOT RUN |
| XML/path/transform validity | Malformed XML, invalid geometry, nonfinite numbers and unsupported syntax refuse without a candidate commitment | NOT RUN |
| Resource policy | DTD/entities, scripts, event handlers, foreign content, styles, fonts/text, images/animation and external references refuse | NOT RUN |
| IDs and references | Duplicate IDs, unresolved/local-reference changes and unsupported namespaces refuse | NOT RUN |
| Metadata/accessibility | Viewport/dimensions, required title/description, accessibility attributes, metadata and license comments (including meaningful whitespace) retain the profile's declared identity | NOT RUN |
| Source preservation | Complete original bytes, identity and observed properties remain unchanged after success, refusal and cancellation | NOT RUN |
| Paths and collision handling | Spaces/Unicode paths work; links, unsafe paths and occupied publication namespaces refuse | NOT RUN |
| Nonbenefit | Equal-size/larger outputs never become verified optimization candidates | NOT RUN |
| Provider identity | Wrong version/hash, changed executable/bundle/configuration and malformed/truncated provider output refuse | NOT RUN |
| Independent comparison | Deliberately changed render pixels/dimensions refuse; missing renderer or failed decode never counts as accepted | NOT RUN |
| Boundaries/cancellation | Timeout, stdout/stderr caps, cancellation and provider failure retain no accepted partial result | NOT RUN |
| Artifact sealing/recovery | Marker/member/confirmation tampering, links, incomplete staging, missing post-rename synchronization confirmation and repeated inspection/recovery preserve the existing no-replace/private-state guarantees | NOT RUN |

These are required assertions and real-provider probes, not an assertion that
every listed case has already executed. Test-source coverage and its limitations
must be reconciled against the final diff before handoff.

## Actual optional-provider pass

Use only disposable fictional vectors, separately prepared providers and
private fresh state. Record exact source commit, Optiflow binary digest, declared
and observed Node/bundle/renderer identities, driver/configuration identity,
fixed argv, limits, source/candidate identities and each independent result.

At least one genuine SVGO 4.0.0 browser bundle and genuine resvg 0.45.1 CLI must
be exercised. Synthetic/fake-provider tests can verify plumbing and refusals;
they cannot qualify compatibility with the real tools.

Repeat the fixed source fixture with a new plan and fresh candidate namespace;
compare the candidate byte identity and bounded semantic/render evidence.
Artifact-set IDs and observation timing can legitimately differ. Re-run a
changed source, changed provider, malformed SVG, deliberately altered pixels,
nonbenefit, cancellation and unavailable-renderer case. Preserve the original
fixture inventory for all outcomes.

The declared exact-RGBA result is limited to the selected renderer/configuration
and fixed viewport suite. It is not universal SVG/browser/font/perceptual
equivalence. Unsupported content remains refused rather than silently omitted.

## Native and resource limits

| Environment | Status |
| --- | --- |
| Linux native source/provider/artifact pass | NOT RUN |
| macOS x86_64 native source/provider/artifact pass | NOT RUN |
| macOS ARM64 with separately prepared native renderer | NOT RUN |
| Windows or other target runtime support | No qualification claimed; honor the implemented backend's explicit refusal |

The elapsed field is sampled before publication; final filesystem durability
operations are not preemptible. The runner bounds elapsed work admission,
captured streams and cooperative cancellation
through its selected backend. It is not an OS sandbox. Full provider RSS,
all temporary writes, dynamic system-library identities and elimination of a
hostile final path-swap/exec race are not established by those limits. Native
process/recovery observations must be retained separately from source tests.

## Renderer-domain control

The profile requires integral pixel root dimensions. Pinned resvg 0.45.1 first
integerizes that size and tiny-skia-path 0.11.4 scales the requested width with
f32 ceiling arithmetic. The non-square 3 by 1 fixture must render at 64 by 22,
not 64 by 21. Nonzero f64 values that underflow f32 and collapsing f32 viewBox
extents refuse. These controls do not prove complete high-origin tiny-feature
or nested-transform visibility; exact semantic literal preservation remains
the primary bound. The 16 authored Rust test methods and actual provider
controls remain **NOT RUN**.

## Public evidence and closeout

Keep raw provider output, local absolute paths, private state and unrelated
source files out of the repository and public site. Publish only deliberately
prepared public-safe fixture summaries, hashes, command/result classifications,
exact source revisions and material limitations. A supplied expected digest is
not an official upstream checksum; observed identity and publisher provenance
are separate.

Append real results here with date, exact integrated commit, actual commands,
tool identities and failures/skips. Keep authored source, executed unit tests,
real providers, native qualification, release availability and human ADR
disposition separate. Do not close #231, #135 or a release gate merely because a
draft merges or this ledger exists.
