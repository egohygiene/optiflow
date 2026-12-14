# Explicit source geometry

The finite media geometry planner is deliberately separate from ordinary
inventory, replacement and lossless optimization:

~~~sh
optiflow media geometry-plan --request selected-geometry.json --json
~~~

SDK: media_geometry::Request::from_json_slice and media_geometry::resolve.
It performs integer-only preparation from supplied geometry, with no media
read, provider, source replacement or implicit processing. The later preview
owner must bind the declared dimensions/clock to the actual observed source.

The first profile admits even 2..8192 dimensions, square pixels and rotation0.
Anamorphic, rotated, odd/unsupported geometry refuses; there is no silent
autorotation, de-anamorphosis or invented source aspect. Output alignment is
explicit power-of-two2..256, while crop/padding offsets obey 4:2:0 alignment.
Scaling is explicitly Lanczos. Upscaling and scaling aspect distortion require
independent true permissions; neither implies recovered detail.

Supported operations:

- crop selects an exact in-bounds even rectangle, with an optional explicit
  output size; null output preserves native cropped dimensions.
- aspect_crop selects a native crop using an explicit rational aspect, anchor,
  offsets and rounding policy.
- cover selects an aspect crop and scales it to the explicit canvas.
- contain scales to the largest exactly aspect-preserving aligned rectangle
  within the canvas, then adds explicitly selected opaque RGB padding.
- stretch directly scales to the canvas and needs aspect-distortion permission
  whenever the actual ratio changes.

Nine anchors and even x/y offsets are finite vocabulary. Out-of-range offsets
refuse rather than clamp. Center alignment can move a nominal integer anchor
by one pixel; anchor_alignment_shift records the adjustment. Padding records
left/top/right/bottom independently.

[The reference request](../examples/media/geometry-request.json) selects
1280×720→576×1024 cover with aligned_edges. It resolves crop404×720 at(438,0),
then explicit upscale with scaling aspect factor405/404 and requested-crop
aspect factor404/405. Those small adjustments are **reported distortion**, not
an exact9:16 native crop. This matches the intake's explicitly rounded geometry,
without making a blur-detector or lost-detail claim.

With exact_aspect, the same source/canvas selects crop396×704 at(442,8);
that smaller aligned rectangle preserves exact9:16 and scaling aspect1.
For contain, the reference source becomes576×324 with black padding350 pixels
at top and bottom. Actual plan fields, not assumed defaults, own every value.

The returned fixed filter chain is constructed only from validated numbers,
one supported scaler and typed RGB bytes. No arbitrary FFmpeg filter/program
is accepted. Plan identity covers all source declarations, operation, output,
permissions, rounding and effective geometry. All provider/native/mutation
flags remain false. Geometry correctness is separate from backend/device
qualification, final decode and human-visible quality.

Eight SDK and one CLI controls are authored, **NOT RUN**. No compiler, tests,
formatter/linter/schema engine, native media/provider or CI ran.

The source now includes the [bounded preview](media-previews.md) and separate
[transformed-reference review](media-preview-comparisons.md) paths. The latter
records measured original and relative candidate clocks, complete framehash
pairing and selected independently decoded PNGs with a private HTML page.
Backend/platform/native/media/corruption/creative acceptance remains separate
under#256/#135 and the final suite pass; authored controls do not satisfy it.
