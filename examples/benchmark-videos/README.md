# Local video benchmark pack

This pack lets you try **read-only Optiflow scanning and duplicate review on your
Mac** without using personal media. Four actual YUV4MPEG2 video seeds and a PCM WAV
track are checked in under [seeds/](seeds/); together they are 3,703,492 bytes
(about 3.53 MiB). They are generated specifically for this repository under its
MIT license, with no downloaded creative assets or paid services.

The setup command turns them into H.264/AAC MP4s using your local FFmpeg. MP4
outputs and reports stay in a private local cache; encoded MP4s are not checked
in. The larger profile uses local FFmpeg test sources instead of enlarging Git.

## Build and measure together

Run `task media:verify:benchmark` or `node scripts/verify-media-source.mjs --benchmark`
from a clean checkout with Rust, Node, FFmpeg and ffprobe. The opt-in command
runs the source checks, gets the executable from Cargo's build messages, then
creates a fresh quick pack and checks all four scan/plan passes against the
saved report. Look for `result.json` in the printed local run directory.
A failure retains the logs. The results measure scan times only. They grant
no optimization, deletion, preview or release approval.

## Mac quickstart

You need Homebrew, Git, and working Xcode command-line tools. These commands fetch
dependencies and the pinned published source; fixture creation and scans then run
locally. There are no npm dependencies or hosted CI jobs.

~~~sh
brew install node ffmpeg go-task rust

git clone https://github.com/egohygiene/optiflow.git optiflow-bench
cd optiflow-bench

cargo install --locked \
  --git https://github.com/egohygiene/optiflow \
  --rev b82599a2231e997d42fd9f26f4b59587f4ae14cf \
  --root "$PWD/.cache/optiflow/stable" optiflow

task bench:self-test
task bench:quick OPTIFLOW_BIN="$PWD/.cache/optiflow/stable/bin/optiflow"
~~~

The explicitly pinned binary above is **v0.1.1**, the previously qualified
read-only product. Its build minimum is Rust 1.85. Read the
[completion roadmap](../../docs/OPTIFLOW-COMPLETION.md) for the unqualified
development paths and the remaining release work.

If Rust reports a missing linker/toolchain, install Apple's command-line tools
with xcode-select --install and retry after installation. If you already have
rustup, select a current stable Rust instead of adding a second Rust installation.

Run the probe-enabled scan as an additional pass:

~~~sh
task bench:probe OPTIFLOW_BIN="$PWD/.cache/optiflow/stable/bin/optiflow"
~~~

For a more useful throughput sample, generate four **12-second 720p/portrait**
videos plus the duplicate, then benchmark them with and without probing:

~~~sh
task bench:standard OPTIFLOW_BIN="$PWD/.cache/optiflow/stable/bin/optiflow"
~~~

You can also open inputs/landscape-motion.mp4 in a normal video player. Audio is
a quiet synthetic tone. No frames, files, or measurements are sent to a service.

## What gets created

| Positive input | Quick profile | Standard profile | Purpose |
| --- | --- | --- | --- |
| landscape-motion.mp4 | 128×72, 2 s | 1280×720, 12 s | Moving synthetic color detail; landscape baseline |
| landscape-copy.mp4 | Independent byte-for-byte copy | Independent byte-for-byte copy | Exactly one known duplicate pair, separate file objects |
| portrait-wrapper.mp4 | 128×72, 2 s | 1280×720, 12 s | Portrait-shaped center inside a wide decorative wrapper |
| portrait-native.mp4 | 72×128, 2 s | 720×1280, 12 s | Native portrait geometry |
| letterbox.mp4 | 128×72, 2 s | 1280×720, 12 s | Wide image with black top/bottom bands |

All positive files target progressive H.264, 30 fps, square pixels, limited-range
BT.709 YUV420 and stereo 48 kHz AAC-LC. Setup requires the libx264 encoder and a
recent FFmpeg supporting the documented flags. It counts decoded video frames,
checks ffprobe metadata, and fully decodes each unique output before writing the
completed manifest. The copy inherits the exact verified bytes. The four unique
outputs must have four different SHA-256 hashes.

Two **separate negatives/** inputs are excluded from ordinary benchmarks:

- video-only.mp4 is valid H.264 without audio. It is outside the current closed,
  audio-required native MP4 candidate profile; inventorying it is still valid.
- truncated.mp4 contains only the first 256 bytes of a generated MP4. Setup must
  observe ffprobe rejection. It is deliberately invalid and must not be used as
  a positive throughput input.

These geometries are useful future crop/contain/cover/stretch inputs. Ordinary
scans do not crop them or establish any geometry-preview acceptance criterion.

Quick generation caps each encoded positive at 8 MiB and the generated media
pack at 48 MiB; standard caps are 64 MiB per positive and 256 MiB aggregate.
FFmpeg runs serially with finite input duration, one encoder thread, an output
byte limit, and a per-command timeout. Metadata/decode checks refuse a clipped
or incomplete output. These limits do not reserve free disk or implement the
native Optiflow resource guard. Logs, state, and retained reports use additional
space. No duration or encoded size is promised beyond these checked limits.

## Long seek source for a ten-second preview

Run `task bench:seek` separately when you need a source longer than five
minutes. This opt-in task creates one 312-second, 1280×720, 30 fps H.264/AAC
MP4 with a centered 404×720 moving pattern. Generation is serial and the file
is capped at 256 MiB. It can take several minutes. The default directory is
`.cache/optiflow/benchmark-seek` or its XDG equivalent. Select a fresh directory
for each run. The command leaves any previous fixtures alone.

The centered marker is bright only in the target interval [300 s, 310 s).
Setup counts 9,360 decoded frames and reads the marker from the encoded file
at both transitions. The manifest includes the observed presentation timestamps
and luma values. Inspecting frame numbers alone cannot detect a shifted marker.

| Original frame | Marker | Position relative to the intended preview |
| --- | --- | --- |
| 8999 | Dark | Last frame before the cut |
| 9000 | Bright | Preview frame 0 |
| 9299 | Bright | Preview frame 299 |
| 9300 | Dark | First excluded frame |

Use the resulting `seek-portrait.mp4` with the [guarded preview workflow](../../docs/media-previews.md)
on a supported worker, choosing 300000 ms start and 10000 ms duration. The
expected window starts at audio sample 14,400,000 and spans 480,000 samples
at 48 kHz. Fixture generation supplies a source file only. A worker still has
to observe the actual MP4, select and enforce limits, create the preview and
perform an independent comparison. This task never starts that process.

## Commands and settings

~~~sh
# Just generate and validate MP4 inputs.
task bench:prepare
task bench:prepare PROFILE=standard

# Scan an already prepared pack; default profile is quick.
task bench:run OPTIFLOW_BIN="/absolute/path/to/optiflow"
task bench:run PROFILE=standard OPTIFLOW_BIN="/absolute/path/to/optiflow"

# Or use Node directly (no Task dependency).
node scripts/optiflow-bench.mjs prepare --profile quick
node scripts/optiflow-bench.mjs run \
  --binary "$PWD/.cache/optiflow/stable/bin/optiflow" --probe
~~~

Every scan requires an explicit binary selection. To inspect current development
source instead of the published baseline, separately run cargo build --locked
--release and select "$PWD/target/release/optiflow". Current main requires Rust
1.89; a build failure remains a failure, not a reason to claim the new paths were
tested. The benchmark records the actual binary's SHA-256 and version; helper
checkout identity is not evidence that the subject binary came from that source.
For the existing local development geometry/preview controls, run task media:verify:source;
it builds the current checkout and runs the targeted Rust checks locally.

Workspace selection, highest precedence first:

1. Node --directory PATH, resolved relative to the repository.
2. OPTIFLOW_BENCH_DIRECTORY.
3. Absolute XDG_CACHE_HOME/optiflow/benchmark (or benchmark-standard).
4. This checkout's .cache/optiflow/benchmark (or benchmark-standard).

For example, select a fresh workspace without touching any earlier run:

~~~sh
OPTIFLOW_BENCH_DIRECTORY="$PWD/.cache/optiflow/my-second-trial" \
  task bench:quick OPTIFLOW_BIN="$PWD/.cache/optiflow/stable/bin/optiflow"
~~~

For the long seek case, run `node scripts/optiflow-bench.mjs seek --directory NEW_PATH`.
Node --ffmpeg PATH and --ffprobe PATH override PATH lookup. Probe-enabled Optiflow
scans discover the selected ffprobe through PATH, so its invocation filename must
be ffprobe. No provider download or automatic version substitution occurs.
Homebrew FFmpeg is suitable for generating this test pack; it does not establish
the exact 8.0.1/Linux guard required by the development native MP4 executor.

A newly created workspace is private (mode 0700). A completed workspace can be
reused only after its profile, seed identity, input inventory, and media hashes
check out. Incomplete, changed, or unowned directories are refused. Choose a new
directory after a failed preparation; the helper does not overwrite or delete
prior artifacts. Existing parent permissions are preserved. The cache is ignored
by Git; do not commit local reports, which contain local paths.

## Reusing a prepared pack

Both profiles check the original five input names, two negative controls,
profile dimensions, duplicate pair, byte totals and file hashes on reuse and
after benchmarking. Keep the manifest and members as ordinary files with a
single link. Keep the workspace, input, negative and report directories free
of symlinks. If a pack fails validation, select a fresh directory and preserve
the old one for inspection. Run `task bench:self-test` to exercise the checks
without transcoding. Use a private workspace that no other process modifies.
A matching local manifest alone cannot authenticate the origin of a pack.

## Reading the result

Each invocation writes a new reports/run-*/benchmark.json and command stdout,
stderr, argv, tool fingerprints, and elapsed time. Failures retain partial
evidence in failure.json and exit nonzero. There are no checked-in timing results.

For each enabled mode (no probe, optionally probe), the benchmark:

1. Starts with a new SQLite state directory and scans only the five positive
   MP4s. It requires complete coverage and a matching zero process/envelope exit.
2. Repeats using that same state and records the reported cache hits.
3. Checks all five paths, byte counts and current observations against the pack.
   Probe mode additionally requires the actual H.264 geometry and stereo 48 kHz
   AAC metadata for every file. Both passes must report the same content hash
   for the two known independent duplicates, with fresh run and artifact IDs.
4. Checks that each plan contains a single review action bound to that scan,
   both expected paths and both complete hash and size preconditions. The
   benchmark never invokes apply or quarantine.
5. Rehashes inputs and verifies file size, modification time, device and inode
   observations before/after. Providers are fingerprinted as well.

“Fresh state” means new Optiflow analysis state, **not a cold operating-system
disk cache**. Aggregate input MiB divided by elapsed scan seconds includes
traversal, SQLite, artifact work, and optionally probing. It is not encoder speed,
disk speed, or the count of bytes actually hashed. A cache hit count is recorded,
not assumed. Small smoke inputs are dominated by startup overhead; standard
inputs remain a synthetic sample, not a forecast for a real library.

Reclaimable bytes are **logical potential**, not physical savings. No files are
removed; physical_reclaimed_bytes remains null. APFS clones, physical allocation,
disconnect/recovery, native resource enforcement, perceptual quality, hardware
acceleration, and release compatibility require their own qualification.

## Seed generation and evidence

The source generator is
[scripts/video-benchmark/seeds.mjs](../../scripts/video-benchmark/seeds.mjs);
[seeds/manifest.json](seeds/manifest.json) binds its hash and each checked-in seed's
hash and structure. node --test tests/video_benchmark.test.mjs independently
regenerates seeds and checks byte equality, truncation/delimiter rejection, audio
alignment, and the benchmark's result-validation contracts.
