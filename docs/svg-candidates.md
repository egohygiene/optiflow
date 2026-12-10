# Source-preserving SVG candidates

Development source for [#231](https://github.com/egohygiene/optiflow/issues/231)
adds an optional static-vector minification profile. It is unqualified source
review material, not a newly published release or a supported-platform claim.
The original SVG is never selected for replacement or disposal by these commands.

The initial profile is intentionally narrow: SVGO 4.0.0 serializes supported
static SVG compactly with `plugins: []`, `multipass: false`, and fixed
`js2svg` options (`pretty: false`, `indent: 0`, `eol: "lf"`,
`finalNewline: true`). It does not run SVGO's default preset, rewrite IDs,
round path coordinates, remove metadata/comments or choose viewport edits.
A fully compact SVG may provide no benefit and is refused as an optimization.
SVGO's parser can normalize comments and some metadata text even without
plugins. The independent preservation checks still apply; a change to required
content refuses commitment rather than being assumed harmless.

## What constitutes an acceptable candidate

A candidate must be strictly smaller, pass the declared independent XML,
geometry and preservation checks, and match rendered RGBA exactly at the fixed
comparison viewports. Byte savings alone are not acceptance. Source/tool
identity changes, missing required validation, unsupported content or a failed
comparison refuse commitment.

Root width/height must be explicit integral pixel dimensions from 1 through
16384, with an explicit finite positive-extent viewBox. Fractional, absent or
non-pixel viewport dimensions require a different transformation/profile; this
optimizer does not infer or rewrite them. The configured decoded-render ceiling
also limits admitted aspect ratios.

The static-vector subset excludes active and resource-dependent content:
scripts/event handlers, DTD/entities, foreign content, styles, rendered text and
font assumptions, images/animation, external references and unsupported drawing
namespaces. Metadata descendants are restricted to data-only records under the selected
SVG/RDF/DC/CC namespace policy; embedding active HTML/CSS/images in metadata
is not a resource-policy exception. XML and SVG path/transform syntax are parsed
independently through pinned Rust parsers. Viewport/dimensions, semantic structure, unique IDs and local
references, accessibility, required metadata and license comments must retain
the profile's declared identity.

A separately prepared resvg CLI 0.45.1 renders both source and candidate with
system-font loading disabled, explicit DPI/language/rendering hints and widths
64, 256 and 1024. Core-owned bounded PNG decoding compares dimensions and RGBA,
with zero allowed sample differences. This is evidence for that exact renderer,
configuration and viewport suite; it is not universal browser, font, perceptual
or all-resolution equivalence.

## Prepare optional providers separately

Optiflow does not download or install providers, run npm/npx or contact a cloud
service. Prepare trusted local providers before planning:

- An explicitly selected Node >=16 executable with its exact expected version
  output and byte hash; the example uses `v22.16.0`.
- The complete SVGO 4.0.0 `dist/svgo.browser.js` bundle, not the Node-specific
  bundle or a repository's ambient module installation.
- A resvg CLI 0.45.1 executable for the intended host.

SVGO's browser Rollup output bundles dependencies and exports `VERSION` and
`optimize`. The provider places the observed bundle in its private work
directory as `svgo.mjs`, alongside an Optiflow-owned fixed driver. It does not
discover project configuration, custom JavaScript plugins or parent packages.
Node options are supplied by the fixed invocation, not inherited environment.

One separate package-preparation option, outside Optiflow, is:

```sh
umask 077
provider_stage="$(mktemp -d "${TMPDIR:-/tmp}/optiflow-svgo.XXXXXX")"
provider_stage="$(cd "$provider_stage" && pwd -P)"
npm pack --ignore-scripts --pack-destination "$provider_stage" svgo@4.0.0
tar -xOf "$provider_stage/svgo-4.0.0.tgz" package/dist/svgo.browser.js \
  > "$provider_stage/svgo-4.0.0.mjs"
tar -xOf "$provider_stage/svgo-4.0.0.tgz" package/LICENSE \
  > "$provider_stage/SVGO-LICENSE"
tar -xOf "$provider_stage/svgo-4.0.0.tgz" package/package.json \
  > "$provider_stage/svgo-package.json"
```

This explicit npm operation uses the network; it is not a product runtime step.
Retain the package archive/integrity metadata and license with the controlled
provider installation. If redistributing the bundle, retain applicable bundled
dependency notices as well. This change ships no third-party provider bundle.

The upstream resvg 0.45.1 release lists a macOS x86_64 asset but no macOS ARM64
asset. A separately prepared native source build is an option:

```sh
cargo install --locked --git https://github.com/linebender/resvg \
  --rev 1b6c2fddbcbeffa8135df4323b02aaae84890907 \
  --bin resvg --root "/absolute/owned/resvg-0.45.1" resvg
```

That command is preparation guidance, not an executed/native-qualified result.
Do not substitute a different renderer version silently. See
[provenance](work/231/LOCK_PROVENANCE.md) for selected revisions, licenses,
observed upstream asset limitations and manually assembled parser lockfile.

Provider path/version/hash declarations, observed byte identity and official
publisher provenance are distinct. A supplied expected hash is not an observed
official release checksum. Use trusted controlled provider locations; the runner
does not establish an OS sandbox or eliminate a hostile final path-swap race.

## Plan, produce and inspect

Use the development checkout containing the SVG feature. Build and execute the
actual candidate binary; historical release version strings alone do not prove
this feature is installed.

```sh
cargo build --locked
opti="$PWD/target/debug/optiflow"
umask 077
svg_state="$(mktemp -d "${TMPDIR:-/tmp}/optiflow-svg-state.XXXXXX")"
svg_state="$(cd "$svg_state" && pwd -P)"
```

Copy [the request example](../examples/svg-candidate-request-v1.json), then select
a disposable vector and explicitly prepared provider paths. The request carries
operator-declared BLAKE3-256 hashes for the Node executable, complete SVGO bundle
and resvg executable. Replace example paths and hash placeholders; a guessed
hash is not usable. An available `b3sum` utility can produce those three values:

```sh
b3sum "/absolute/path/to/node" \
  "/absolute/path/to/svgo-4.0.0.mjs" "/absolute/path/to/resvg"
```

Keep the state directory private and separate from the source. Then use the closed [request](../schemas/svg-candidate-request-v1.schema.json) and
[plan](../schemas/svg-candidate-plan-v1.schema.json) interfaces:

```sh
"$opti" --no-config --state-directory "$svg_state" --json \
  candidate svg plan --request request.json --output plan.json
"$opti" --no-config --state-directory "$svg_state" --json \
  candidate svg produce --plan plan.json
```

Planning binds selected source, provider and profile inputs without launching
providers. It observes selected files and validates the static SVG; declared
provider version strings are checked only when production actually runs them.
Production revalidates that selection, supplies bounded captured source bytes to
the optimizer, independently validates and compares the result, rechecks the
original and publishes only a complete separate SVG candidate set. A
source/provider change requires a new plan.

Use the returned canonical UUID for inspection or recovery:

```sh
"$opti" --no-config --state-directory "$svg_state" --json \
  candidate svg status --id RETURNED_UUID
"$opti" --no-config --state-directory "$svg_state" --json \
  candidate svg recover --id RETURNED_UUID
```

SVG artifacts use a distinct protocol and private `svg-candidates` child root.
A complete UUID directory contains `candidate.svg`, `evidence.json`,
`svg-candidate-artifact-set.json` and `publication-confirmation.json`.
The confirmation binds the canonical set ID and marker BLAKE3 and is written
only after no-replace rename and successful parent-directory synchronization.
A visible set missing that confirmation remains incomplete; read-only recovery
never manufactures or promotes the confirmation. The operator-owned state root must already
exist with private 0700 permissions; the CLI creates only its SVG child through
the validated directory boundary. Existing PNG/video markers, schemas and
recovery meanings do not change. Status/recovery classifies retained state and
preserves ambiguous incomplete work; it does not automatically delete it.
Inspection/recovery does not promote the SVG or grant original replacement
authority. A committed result is still a separately reviewable candidate.

## Limits and current status

Every source/provider path must be absolute and fully resolved to a regular
file, with no symbolic link in any component. On macOS, temporary directories
are canonicalized above because /var and /tmp often resolve through links;
Homebrew bin/opt links must select the actual Cellar executable path.

The structural check preserves the selected SVG's semantic literals, including
geometry and transforms. The renderer still computes with f32: exact pixel
agreement at these three viewports does not establish that every f64 feature
remains visible or behaves identically in other renderers and resolutions.
High-origin tiny features and precision accumulated through nested transforms
remain preservation limits; both compared images can omit the same feature.
Explicit underflow/collapsed-viewBox refusals narrow that limit without
providing universal visibility proof. Actual provider and native qualification
remain **NOT RUN**.


The request defaults to 4 MiB source/candidate documents, 16 MiB encoded render
captures, 32 MiB decoded renders, 64 MiB executable observations, 16 MiB bundle
observations and a 30-second elapsed bound; these are explicit admission bounds,
not permission to exceed fixed profile ceilings. Timing evidence is sampled
before publication. Deadline/cancellation checks are cooperative at operation
boundaries; final filesystem durability operations are not preemptible.
Input/candidate bytes,
XML/geometry complexity, decoded images, capture streams,
elapsed work and cancellation use explicit profile bounds. Providers run through
the existing direct subprocess backend. Full provider RSS and all temporary
filesystem writes are not measured or enforced by those bounds; native
process/recovery behavior needs its own proof. Unsupported backends refuse
rather than claiming equivalent containment.

The new build, tests, actual SVGO/resvg comparison, artifact interruption/recovery
and native passes are **NOT RUN** because the execution environment was
unavailable. The authored checks and required real-provider controls are in the
[validation ledger](work/231/VALIDATION.md). Source inclusion or merge does not
turn any compatibility row green or close retained native/release gates.

## Pinned renderer stdin context

The resvg0.45.1 CLI prints an unconditional stderr warning for stdin without
an explicit resource directory. The adapter now supplies `--resources-dir .`
inside its existing private provider work directory. External resource references
remain refused by SVG admission; this does not authorize a source-directory or
network lookup. Unexpected stderr still refuses the candidate.

The renderer context is recorded in the hashed optimizer policy, so an older
plan cannot silently inherit the changed invocation. Upstream source inspection
at [resvg v0.45.1](https://github.com/linebender/resvg/blob/v0.45.1/crates/resvg/src/main.rs)
identified the mismatch. The fixture requires the explicit context, and a
separate unexpected-stderr control retains refusal and source preservation.
These controls and actual native rendering remain **NOT RUN**.
