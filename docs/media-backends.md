# Explicit media backend preparation

The optional media backend planner resolves a closed request into an exact
requested/effective profile before any provider runs:

~~~sh
optiflow media backend-plan --request selected-backend.json --json
~~~

SDK: media_backend::Request::from_json_slice and media_backend::resolve.
The CLI reads only the selected request, bypasses ambient configuration/state,
and refuses an explicit --config override. It performs no tool discovery,
subprocess, media read, installation, encode or fallback after invocation.

[The synthetic example](../examples/media/backend-request.json) declares a
MediaCodec/NV12/staged-TS request and a complete same-size software fallback.
Its repeated-letter digests are placeholders, not measurements of installed tools.
Replace provider/build/host identities with records belonging to the selected
binary before using the plan as input to later processing.

Six fixed backend names map to libx264, h264_mediacodec, h264_videotoolbox,
h264_nvenc, h264_qsv and h264_vaapi. Hardware mappings are declared vocabulary,
**not executable or qualified hardware support**. The current planner prepares
only direct MP4/yuv420p software candidates. Hardware without an explicit
software fallback returns selection=unavailable and no effective profile.
Fallback specifies its own container/pixel/alignment policy and must preserve
selected dimensions. No resize, hidden pixel conversion, retry or later
software substitution is implicit.

The request has exact content/build digests, tool version, host OS/architecture,
dimensions, pixel/container policy and power-of-two alignment. Evidence references
are scoped to that complete subject. Compiled/listed, initialized, sample
operational, independently decoded, perceptually reviewed and container
compatible stages are independent. Duplicate stages or foreign subjects refuse.
A caller-supplied record is not authenticated native evidence, and even all six
references cannot enable the unqualified hardware runner.

Plans expose requested/effective profiles, selection reason, exact semantic
digest and evidence origin. provider_invoked, native_qualified,
execution_authority, automatic_retry and post_invocation_fallback stay false.
A later explicitly invoked candidate owner still validates its actual source,
provider/build, formats, resource policy and output independently.

The Termux report in #256 retains its actual limited manual subject; an encoder
being listed or a null-output run does not establish corruption-free MP4 output.
The conditional TS/remux path is declared only. Native device identity,
independent decode/visual integrity, long-duration performance, thermal/storage
behavior and other host families remain later qualification.

Seven controls are authored, **NOT RUN**. No compiler, tests, formatter, linter,
schema engine, provider/device or CI ran. #256 remains open. This checkpoint
does not adopt a shared crate, change mutation gates or publish a release.
