# Explicit short geometry previews

A preview is an explicitly selected lossy processing operation. Ordinary scans,
backend plans and geometry plans never create one.

~~~sh
optiflow media preview-plan --request selected-preview.json --json
optiflow media preview-run --request selected-preview.json --json
optiflow media preview-status --pin selected-preview-pin.json --json
~~~

SDK: mp4_delivery::preview::{PreviewRequest,plan,run,inspect,inspect_with_cancel}.
preview-run returns a versioned Pin with a new private directory and independent
receipt digest. Save that exact result as the status pin; do not reconstruct it
from an untrusted receipt. A normal structured CLI result contains it under result.
The resulting candidate.mp4 is an independently watchable short file.
No player is launched automatically and no source or clean master is replaced.

## Explicit first profile

The new path reuses the existing MP4 source/tool observation, bounded subprocess,
Linux cgroup/tmpfs guard, clock/container observer, full-decode parser and private
no-clobber member owner. It does not introduce a second process engine or grant
a source mutation/replacement/upload authority.

Native execution requires the existing observed **Linux user-manager guard**,
FFmpeg/ffprobe exactly8.0.1, pinned safe tool/helper bytes and two existing private
root directories. Other hosts are unavailable for this execution profile.
Pure backend/geometry preparation stays independently usable. No Android,
macOS, Windows or hardware row is promoted.

The current source domain is unchanged: singly linked, self-contained progressive
square-pixel, unrotated SDR H264/yuv420p MP4 plus one mono/stereo AAC-LC track at
44100/48000Hz, current bounded edits/metadata, input≤512MiB, duration≤15minutes,
and at most36000 video samples/50000 audio packets. The motivating hour-long
Termux input is outside this initial closed profile. No arbitrary FFmpeg source,
container, network input, filter or unobserved feature is admitted.

[The request template](../examples/media/preview-request.json.in) contains
synthetic repeated-letter pins and placeholder absolute paths, not installed
tool identities. Select actual source/tools, private work/artifact roots,
systemd-run/systemctl/helper/user-bus pins and existing sandbox quotas.
The backend content digest must equal selected FFmpeg bytes; its build digest
is BLAKE3 of the exact full FFmpeg -version stdout capture, checked again at run.
Host OS/architecture must match the actual executing host. No model/service/
package/tool installation or implicit fallback occurs.

configuration borrows existing MP4 source/tool/resource admission. Its original
full-media encoder recipe is not executed. The separate preview job owns every
actual window/audio/geometry argument; old v1 job bytes, decoder recipes and
full-media audio-copy behavior remain unchanged.

## Window, geometry, audio and bounds

Select an explicit positive window≤30seconds, with at most1800 frames and exact
millisecond boundaries representable in the source frame/sample/movie clocks.
Out-of-range, nonaligned or nonzero edited-track origins refuse. The retained
plan records original first frame/audio sample, frame/sample counts and exact
rational duration. It performs no rounding of the selected temporal boundaries.
Planning also checks the sample-table presentation endpoints and both track
timescales. An edit list cannot supply missing frames or AAC samples. AAC
priming may start before zero. The original packet budget must reach the
absolute end of the selection and the candidate budget must reach its rebased
end. Complete decoded sample and tail checks still run after encoding.

The existing independent source observer binds actual dimensions; native probe
then confirms stream/codec/color/SAR scope before encoding. Effective backend
must be software/direct-MP4/yuv420p at the exact selected geometry and alignment.
Initial output dimensions stay within4096×2160; geometry permissions still apply.
A fixed accurate input seek and bounded output window avoid an implicit
full-duration job. The selected preview presentation clock is rebased to zero;
original source offsets remain in its plan. No hidden fps change or shortest
trimming is allowed.

This first preview explicitly requires audio.kind=reencode_aac and a selected
64–512kbit/s bitrate. It retains original channel count and sample rate, but is
**not exact PCM/audio-copy preservation**. Selecting audio copy refuses instead
of pretending arbitrary AAC cuts are exact. The full source/archival master
stays untouched. Candidate logical audio/video duration, decoded frame counts
and clocks are independently checked. Up to2048 extra decoded raw AAC tail
samples are reported separately from the exact edited presentation window;
unknown or shorter extents refuse.

Plan and run start their API operation clock before request validation.
Standalone planning enforces the selected elapsed limit, and execution reuses
the same start through read-only admission, native calls and source/tool
rechecks. CLI document reading/parsing precedes this API operation clock. Existing provider subtree-memory/tmpfs quotas, bounded
stdout/stderr/input/output/working-storage settings and capacity observations
remain active. They are not universal host RSS or physical-space reservations.
The input is fully hashed for provenance even though only the selected media
window is decoded/encoded. Filesystem/parser calls remain cooperatively bounded;
a blocked host syscall cannot be preempted by a cancellation flag.

## Private result and retained inspection

The source/tool/resource subject is rechecked before the final preview.json
receipt. Four owned files are retained: intent.json, candidate.mp4, evidence.json
and preview.json. Complete candidate container/native decode, actual arguments,
build/probe/framehash captures and all digests are joined. A failure may leave
a private partial attempt without a completion receipt; retain it for diagnosis.
Publication and final readback use the operation's cancellation/deadline token.
If interruption occurs after receipt write/sync, a complete private preview may
remain despite an error return; retain the attempt for durable-state review.
No automatic adoption or retry follows.

The CLI passes its cancellation signal through retained status checks. SDK callers
may use inspect_with_cancel; inspect remains the compatible no-token wrapper.
The existing private reader checks between 64KiB member reads, and candidate
hashing/container/member checks use the same cancellation callback. Cancellation
never returns a partial successful Inspection. Individual blocked filesystem
calls and a single bounded schema/JSON parse cannot be preempted.

Private member names must be single literal basenames. Absolute, parent,
nested and control-character paths refuse before opening or creating a member;
normal Unicode, dotfiles and literal metacharacters remain valid names.
Retained metadata uses its declared exact length within the format cap. The
candidate is admitted against the receipt length and the frozen request's byte
limit before hashing/container parsing. Final status rechecks the receipt bytes.
These observations do not lock the filesystem against concurrent changes.

Status checks the independently selected receipt pin, exact membership/content,
retained plan/job/argument/probe/trace joins and current candidate container.
It does not reopen the original source or rerun FFmpeg. Retained decode
observations and fresh current-native decode remain distinct.

The result state is complete_private_preview_requires_review. It is **not** a
production MP4 artifact-set, a lossless optimization, an original replacement or
a publishing approval. Existing replacement/MP4 artifact readers do not consume
this preview receipt. No minimum savings or smaller-than-original claim is made.

Full candidate decode does not prove useful or corruption-free pixels.
visual_reference_comparison=false, audio_content_equivalence=false and
native_qualified=false remain explicit in this original v1 preview artifact.

The additive [comparison path](media-preview-comparisons.md) can retain actual
transformed-source/preview frame pairing and full-resolution before/after PNGs
in a separate private artifact. It preserves original timestamps, validates
candidate-relative clocks and offers a static local review page. It does not
rewrite this preview's flags or establish visual approval. Source-specific
perceptual thresholds, stripe/green corruption calibration, human review,
hardware component/container/pipe coverage and longer-run resource behavior
remain under#256/#135 and final Flow88. Neither artifact qualifies a backend or
authorizes an expensive production run.

SDK/transport/CLI controls, including the added guarded-reader and retained-status
cancellation controls, are authored, **NOT RUN**. Compiler, tests,
formatter/linter/schema engines and actual provider/media/hardware/native
execution remain NOT RUN. Local #257 verification is authorized but currently
blocked by runner availability. No paid CI is authorized or requested. No release or supported-platform claim is made.
