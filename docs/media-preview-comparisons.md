# Compare a cropped or resized preview

The explicit comparison path keeps an existing private preview and its original
unchanged, decodes a transformed source reference and the candidate, and writes
selected full-resolution before/after PNGs with a local review page.

The ordinary preview remains usable without this extra operation. Comparison
has its own worker pin, output root and finite budgets. It performs no video
candidate encode, optimization, replacement, model request or upload.

This is current development source awaiting the agreed final sweep. Compiler,
tests, schema engines and actual native/media execution are NOT RUN here.
The existing execution profile requires the observed Linux user-manager guard
and exact pinned FFmpeg/ffprobe8.0.1. macOS, Windows, Android/Termux, hardware and
the motivating hour-long source remain unqualified/unavailable for this runner.
Pure geometry preparation remains independent.

## Select the actual preview and worker

First follow [short previews](media-previews.md). Retain the exact Pin returned
by preview-run under the machine result's result field. A copied candidate or
an invented receipt digest is insufficient.

Copy [the inert comparison request](../examples/media/preview-comparison-request.json.in).
Replace its preview Pin and worker path/BLAKE3 digest with actual values, and
select an existing private output_root outside the original preview and inputs.
Use a comparison-capable independently built optiflow helper. Selecting this
new helper does not rewrite the old preview's producer identity.

Source bytes, exact original clocks/geometry, FFmpeg build and remaining guard
tool pins must still match. A newer comparison helper is an explicit independent
analysis dependency; it is never silently substituted. Missing/changed inputs,
unsupported media, insufficient capacity or a mismatched build refuse.

frame_ordinals is an explicit sorted unique selection of one to three zero-based
preview frames. The template chooses frame0. For a10second/30fps preview with
300frames, [0,149,299] selects first/middle/last. Use the actual planned frame
count; out-of-range frames refuse. Each pair records the original frame ordinal
and measured original timestamp alongside the relative preview timestamp.

The request declares elapsed time, total output, working bytes and host-payload
admission. PNG bounds derive from actual canvas pixels; complete trace bounds
derive from the selected frame count. The plan refuses an insufficient declared
budget before starting a provider. Existing provider memory/tmpfs/process limits
and observed reserve checks remain. They do not attest whole-host RSS, physical
reservation, shared pools or hard preemption of a blocked filesystem call.

## Commands for the later verification session

Use the selected candidate binary, not the published v0.1.1 release:

```sh
/absolute/independently-built/optiflow --json media preview-compare-plan --request /absolute/private/comparison.json
/absolute/independently-built/optiflow --json media preview-compare-run --request /absolute/private/comparison.json
/absolute/independently-built/optiflow --json media preview-compare-status --pin /absolute/private/comparison-pin.json
```

Equivalent Task commands use environment delivery and quoted argv values, and
perform no implicit build or installation:

```sh
task media:preview:compare:plan OPTIFLOW_BIN=/absolute/independently-built/optiflow REQUEST=/absolute/private/comparison.json
task media:preview:compare:run OPTIFLOW_BIN=/absolute/independently-built/optiflow REQUEST=/absolute/private/comparison.json
task media:preview:compare:status OPTIFLOW_BIN=/absolute/independently-built/optiflow PIN=/absolute/private/comparison-pin.json
```

Plan performs bounded source/preview/tool observations without a provider or a
new artifact. Run is the explicit native processing action. Save its exact result
Pin separately; status expects that pin, not the entire command envelope.
Status does not reopen the original or perform a fresh native decode.

Each retained member's declared byte count is its read ceiling, within the
owning format/geometry limit. Repeated HTML and PNG reads are checked against
the receipt as well as reconstructed HTML/raster evidence; a larger cap cannot
hide growth or conflicting capture declarations. Members use a flat basename
namespace. These checks do not claim an atomic filesystem snapshot.

Plan/run clocks begin at API entry before request validation; execution shares
that original start with planning and native work. CLI document parsing occurs
before the API clock. Planning, execution, publication and retained inspection
pass their existing cancellation/shared deadline through every upstream preview
recheck. Retained
metadata, traces and PNGs use the same guarded private reader. Checks are
cooperative between bounded reads/hashes/parses; a blocked syscall or one
bounded schema/JSON operation cannot be preempted. A cancellation does not
produce a partial successful Inspection.

A run creates a new private media-comparison directory. It writes intent,
reference/candidate framehashes, PNG pairs, evidence and review.html, then commits
comparison.json last. Existing/partial work is not adopted, overwritten or
automatically retried. Keep a failed partial attempt for diagnosis.

An interruption after receipt write/sync can leave a complete private artifact
even when the command returns an error. Retain that directory and any previously
returned independent pin; investigate the durable state before another explicit
attempt. No automatic adoption or retry is introduced.

## Review the result

The status result names review_page and review_pngs. Open review.html manually
and keep it with its adjacent PNG files. The page is static, private and
self-contained. It shows the same crop/scale/pad geometry for reference and
candidate, exact selected frame numbers and original/preview times. It launches
no player, script, network request or upload. Check final video/player color and
motion separately; still images and browser display are not that qualification.

Reference hashes retain actual original timestamps through the guarded decoder.
They must match the selected source clock grid; a rebased, shifted, missing or
wrong-size reference refuses. Candidate hashes come from a new full candidate
decode and independent MP4 clock/raster observation. The shared complete-decode
parser validates every pair before deriving counts.

Equal/different YUV420p SHA256 frame hashes describe decoded samples only.
Lossy H264 can change every frame; a difference is not automatically a defect,
and an equal hash count is not creative approval or deletion authority.
Independent PNG observation verifies full image structure, checksums, RGB8
precision, geometry and decoded sample identity. Both images use the same
explicit BT709-to-RGB8 display conversion. No perceptual quality score or
corruption-calibration threshold is fabricated.

The original preview's v1 receipt and its visual_reference_comparison=false flag
remain unchanged. The new artifact records its own complete reference/candidate
decode, selected review PNGs and observations at capture. Retained status checks
current private bytes and the pinned upstream preview; it never upgrades those
facts to current-original freshness, new native decode, visual approval, qualified
hardware/platform, lossless media, replacement or publication readiness.

Native seek/frame/color/audio, corruption fixtures and perceptual calibration,
guard/resource/fault/long-run behavior, other hosts and final release gates remain
in [#256](https://github.com/egohygiene/optiflow/issues/256),
[#135](https://github.com/egohygiene/optiflow/issues/135) and
[Flow88](https://github.com/egohygiene/flow/issues/88).
