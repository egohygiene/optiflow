# Local verification for Optiflow #257 — December 16, 2026

Tracking owner: [Flow #88](https://github.com/egohygiene/flow/issues/88).
The [six original criteria](https://github.com/egohygiene/optiflow/issues/257)
remain required after administrative consolidation. **0/6 are verified.**

## Current source and authorization

The preceding #268 -> #269 -> #270 source batch merged at
`9f3a689117b3d633367b5bcd309e6ab21dff3f31`. The next batch #278 -> #279 -> #280
is also merged in order; main was read back at
`de18450a5fc2186b8fb18ed088449a29fd352f61`, preserving the final draft tree and
ordered merge parents. These are source integrations, not executed acceptance.

The current draft stack continues with #281 (shared plan/run deadlines from API
entry), #282 (single-basename private member containment), and this exact-bound
readback checkpoint. Retained reads use recorded lengths within their format
caps; candidate observation also enforces the frozen request limit. Repeated
PNG/HTML observations stay joined to their receipt declarations. No schema,
provider recipe, native guard, source mutation or qualification flag changes.

The existing `task media:verify:source` selection includes the newly authored
clock, containment and exact-length controls. None has run. Normal `inspect`
wrappers remain available; cancellable variants propagate the supplied token.

Local builds, tests, schema checks and synthetic native #257 verification are
explicitly authorized. Paid CI is excluded. Other releases, private-media
processing, original replacement/disposal/upload, hardware/platform qualification,
creative decisions and unratified architecture remain separately gated.
The selected local runner is unavailable; no compiler, test, formatter, linter,
schema engine or native command in this packet has run.

## Local source controls

From the exact candidate checkout, with its normal Rust toolchain and Cargo
lockfile, run:

~~~sh
task media:verify:source
~~~

The equivalent commands when Task is not installed are:

~~~sh
cargo build --locked --all-targets
cargo test --locked --lib media_geometry::tests
cargo test --locked --test media_geometry_cli
cargo test --locked --lib candidate_artifact::tests
cargo test --locked --lib mp4_delivery::preview
~~~

These are local commands. They neither dispatch hosted CI nor install a media
provider. Cargo may obtain missing locked build dependencies. Retain actual
exit codes, command output, toolchain/host and exact source revision. Repair
observed failures on draft branches and repeat the affected checks. Synthetic
controls and a successful build do not establish native acceptance.

Run applicable repository formatter/linter/schema checks as well; record any
unresolved baseline failures explicitly. Do not weaken controls to obtain green.

## Native prerequisites and invocation

Use the [preview guide](../../media-previews.md) and
[comparison guide](../../media-preview-comparisons.md). Native execution requires
actual Linux user-manager/cgroup/tmpfs guard observations, exact pinned
FFmpeg/ffprobe 8.0.1 and an independently selected comparison-capable helper.
The request templates contain inert placeholder pins, not installed identities.

Use generated H264/yuv420p/BT.709 square-pixel, unrotated MP4 fixtures with one
supported AAC-LC track. Keep private fixtures and output in explicitly selected
directories, such as a project-local `.cache/optiflow/257` workspace.
Preserve the existing bounds: source at most 512MiB/15minutes, selected window
at most 30seconds/1800frames. The hour-long Termux input and other hosts/hardware
remain outside this runner. Do not fake guard receipts or substitute an
unguarded encode for this acceptance pass.

The additive Task aliases require the actual explicit binary/request/pin:

~~~sh
task media:geometry:plan OPTIFLOW_BIN=/absolute/pinned/optiflow REQUEST=/absolute/private/geometry.json
task media:preview:plan OPTIFLOW_BIN=/absolute/pinned/optiflow REQUEST=/absolute/private/preview.json
task media:preview:run OPTIFLOW_BIN=/absolute/pinned/optiflow REQUEST=/absolute/private/preview.json
task media:preview:status OPTIFLOW_BIN=/absolute/pinned/optiflow PIN=/absolute/private/preview-pin.json
task media:preview:compare:plan OPTIFLOW_BIN=/absolute/analysis/optiflow REQUEST=/absolute/private/comparison.json
task media:preview:compare:run OPTIFLOW_BIN=/absolute/analysis/optiflow REQUEST=/absolute/private/comparison.json
task media:preview:compare:status OPTIFLOW_BIN=/absolute/analysis/optiflow PIN=/absolute/private/comparison-pin.json
~~~

Plan is observation/preparation; run is the explicit processing action.
Retain each actual returned result pin independently from its artifact, with
the complete private evidence directory. No player starts automatically.
The short candidate is independently watchable in a separately selected player
where available; player color/motion and human creative approval stay distinct.

## Required acceptance observations

| Criterion | Evidence still needed |
| --- | --- |
| 1 — typed geometry | SDK/CLI/schema agreement, effective crop/canvas/padding/rounding, separate upscale/stretch permission and unsupported/out-of-bounds refusal; unchanged source bytes. |
| 2 — bounded preview | Actual fast-seek short export, exact frame/sample window and original/relative clocks, independently usable candidate; optional player use where available. |
| 3 — explicit stages/policies | Actual fixed provider/codec/container/geometry/audio argv and typed joins; preserved rate/color and declared AAC/timeline changes; no hidden fallback, replacement or upscale. |
| 4 — independent comparison/resources | Complete transformed-source and candidate decode, paired clocks, selected PNGs/page, retained readback, real guard/capacity/cancellation/failure observations and receipt-last boundaries. |
| 5 — fixtures and bounds | Center/offset, alignment/odd/SAR/rotation refusal, contain, invalid crop/window, long-source short-work cases and real native outcome records. |
| 6 — reusable surfaces | External SDK/actual CLI controls and request/Task examples; ordinary exports remain independent of optional Android/hardware and no release/ADR acceptance follows. |

At minimum, observe these generated-fixture cases on the actual runner:

- 1280x720, SAR1, 30fps: center crop404x720 at x438, explicit output576x1024,
  with declared 405/404 scaling aspect adjustment. Exact-aspect mode instead
  selects396x704 at x442/y8. Check the independently decoded output.
- Offset +2 gives x440 for the native404x720 aspect crop. Contain576x1024
  selects576x324 with padding left0/top350/right0/bottom350. Stretch and
  upscale each require their own permission; invalid and unsupported requests
  must refuse without implicit normalization or source replacement.
- A 10second window at300seconds in a sufficiently long supported source
  binds original frame9000, exactly300 frames and480000 samples at48kHz.
  Check actual candidate-relative zero origin, logical duration, retained
  original offsets, declared AAC loss and separately recorded raw AAC tail.
- Refuse fractional-frame boundaries, duration over30000ms, more than1800
  frames, windows outside source extent and unsupported edited origins.
  Show that a long supported input still performs only the selected decode/
  transform/encode window, apart from declared complete provenance hashing.
- Compare frames0/149/299 for that300frame example: original absolute and
  preview-relative clocks, two complete traces, six full-resolution RGB8 PNGs
  and a private static review page. Lossy hash differences are not a quality
  threshold or corruption diagnosis. Preserve old preview identities/flags.
- Exercise cancellation before and during work/readback, insufficient declared
  budgets, altered pins/members and incomplete receipts. Use generated copies
  for fault trials; preserve source and canonical successful evidence.
  An interruption after receipt sync may leave a complete private artifact
  despite an error return. Retain and investigate; do not automatically retry
  or adopt a partial directory.
- Verify elapsed planning limits with missing inputs and exhausted clocks before
  any file/provider access. Verify that traversal/nested/parent-symlink member
  names cannot read/create outside entries, and that growth/truncation is refused
  at the declared member length. Conflicting receipt/raster declarations must
  refuse even if individual captures fit the larger geometry/format caps.

## Closing this carried scope

Record the exact final source/binary/provider identities, actual commands,
observed versus expected results, failures/repairs and private artifact pins
for all six criteria. Public tracking receives only suitable synthetic summary
evidence. Current-source readback and authored controls cannot check a criterion.

Only then reconcile the #257 row in Flow #88. Keep broader #256/#135,
creative, platform, long-run and release requirements with their existing owner.
