#!/usr/bin/env node
// Local, read-only smoke benchmark. Node 18+, no npm packages or network calls.
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {seekFixture, validateMarkers} from "./video-benchmark/seek.mjs";
import createSeedCodec from "./video-benchmark/seeds.mjs";
import createBenchmarkContracts from "./video-benchmark/contracts.mjs";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const seedDirectory = path.join(repo, "examples/benchmark-videos/seeds");
const codec = createSeedCodec();
const contracts = createBenchmarkContracts();
const MiB = 1024 * 1024;
const profileNames = ["quick", "standard"];
const usage = [
  "node scripts/optiflow-bench.mjs prepare [--profile quick|standard] [--directory PATH]",
  "node scripts/optiflow-bench.mjs run --binary PATH [--profile quick|standard] [--directory PATH] [--probe]",
  "node scripts/optiflow-bench.mjs quick --binary PATH [--directory PATH] [--probe]",
  "node scripts/optiflow-bench.mjs seek [--directory NEW_PATH]",
  "Options: --ffmpeg PATH --ffprobe PATH (otherwise PATH lookup).",
  "Directory: --directory > OPTIFLOW_BENCH_DIRECTORY > absolute XDG_CACHE_HOME > repo/.cache.",
  "Only generated inputs are scanned; no apply, replacement, quarantine, or deletion."
].join("\n");

function check(condition, message) { if (!condition) throw new Error(message); }
function parse(argv) {
  const command = argv.shift() || "help";
  check(["help", "prepare", "run", "quick", "seek"].includes(command), "unknown command\n" + usage);
  const options = {command, profile: "quick", probe: false};
  const seen = new Set();
  for (let i = 0; i < argv.length; i++) {
    const key = argv[i];
    check(!seen.has(key), "duplicate option: " + key); seen.add(key);
    if (key === "--probe") { options.probe = true; continue; }
    check(["--profile", "--directory", "--binary", "--ffmpeg", "--ffprobe"].includes(key), "unknown option: " + key);
    const value = argv[++i];
    check(value && !value.startsWith("--"), "missing value for " + key);
    options[key.slice(2)] = value;
  }
  check(profileNames.includes(options.profile), "profile must be quick or standard");
  check(command !== "quick" || options.profile === "quick", "quick command requires quick profile");
  if (command === "seek") check(!seen.has("--profile") && !seen.has("--binary") && !options.probe,
    "seek generates its own long fixture and does not run Optiflow");
  return options;
}
function writeJson(file, document) {
  fs.writeFileSync(file, JSON.stringify(document, null, 2) + "\n", {flag: "wx", mode: 0o600});
}
function hashFile(file) {
  const h = createHash("sha256"), buffer = Buffer.alloc(1024 * 1024);
  const fd = fs.openSync(file, "r");
  try {
    let count;
    while ((count = fs.readSync(fd, buffer, 0, buffer.length, null)) > 0) h.update(buffer.subarray(0, count));
  } finally { fs.closeSync(fd); }
  return h.digest("hex");
}
function regular(file) {
  const s = fs.lstatSync(file);
  check(s.isFile() && !s.isSymbolicLink(), "expected regular file: " + file);
  return s;
}
function fingerprint(file) {
  const before = regular(file);
  const sha256 = hashFile(file);
  const after = regular(file);
  check(before.size === after.size && before.mtimeMs === after.mtimeMs && before.ino === after.ino && before.dev === after.dev, "file changed while hashing: " + file);
  return {bytes: after.size, sha256, modified_ms: after.mtimeMs, inode: after.ino, device: after.dev};
}
function rootFor(o) {
  const selected = o.directory || process.env.OPTIFLOW_BENCH_DIRECTORY;
  if (selected) return path.resolve(repo, selected);
  const suffix = o.command === "seek" ? "benchmark-seek" : o.profile === "quick" ? "benchmark" : "benchmark-standard";
  const xdg = process.env.XDG_CACHE_HOME;
  if (xdg) {
    check(path.isAbsolute(xdg), "XDG_CACHE_HOME must be absolute");
    return path.join(xdg, "optiflow", suffix);
  }
  return path.join(repo, ".cache/optiflow", suffix);
}
function cleanEnvironment() {
  // --no-config disables file discovery; this also removes inherited policy overrides.
  return Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("OPTIFLOW_")));
}
function locate(executable, env) {
  const choices = executable.includes("/") || executable.includes("\\") ? [path.resolve(executable)] :
    (env.PATH || "").split(path.delimiter).filter(Boolean).map(p => path.join(p, executable));
  for (const candidate of choices) {
    try {
      fs.accessSync(candidate, fs.constants.X_OK);
      if (fs.statSync(candidate).isFile()) return candidate;
    } catch { /* Continue PATH lookup. */ }
  }
  throw new Error("executable unavailable: " + executable);
}
function tool(executable, env, versionFlag = "-version") {
  const invocation_path = locate(executable, env), real_path = fs.realpathSync(invocation_path);
  const result = spawnSync(invocation_path, [versionFlag], {encoding: "utf8", env, timeout: 15000, maxBuffer: MiB});
  check(!result.error && result.status === 0 && !result.signal, "cannot inspect tool version: " + invocation_path);
  return {invocation_path, real_path, sha256: hashFile(real_path), version: (result.stdout || result.stderr || "").trim().split("\n")[0]};
}
function execute(toolInfo, args, logDirectory, label, options = {}) {
  const started = process.hrtime.bigint();
  const result = spawnSync(toolInfo.invocation_path, args, {
    encoding: "utf8", env: options.env || cleanEnvironment(),
    timeout: options.timeout || 180000, maxBuffer: 16 * MiB
  });
  const elapsed_ms = Number(process.hrtime.bigint() - started) / 1000000;
  fs.writeFileSync(path.join(logDirectory, label + ".stdout.txt"), result.stdout || "", {flag: "wx", mode: 0o600});
  fs.writeFileSync(path.join(logDirectory, label + ".stderr.txt"), result.stderr || "", {flag: "wx", mode: 0o600});
  writeJson(path.join(logDirectory, label + ".command.json"), {
    executable: toolInfo, argv: args, elapsed_ms, exit_code: result.status,
    signal: result.signal, spawn_error: result.error?.message || null
  });
  check(!result.error && !result.signal, label + " failed: " + (result.error?.message || result.signal));
  if (!options.allowFailure) check(result.status === 0, label + " exited " + result.status + "; inspect " + logDirectory);
  return {...result, elapsed_ms};
}
function seedManifest() {
  const manifest = JSON.parse(fs.readFileSync(path.join(seedDirectory, "manifest.json"), "utf8"));
  check(manifest.schema === "optiflow.benchmark-seeds.v1" && manifest.files.length === 5, "unsupported seed manifest");
  check(hashFile(path.join(repo, manifest.generator)) === manifest.generator_sha256, "seed generator differs from manifest");
  for (const entry of manifest.files) {
    check(entry.file === path.basename(entry.file), "invalid seed member path");
    const file = path.join(seedDirectory, entry.file), b = fs.readFileSync(file);
    check(b.length === entry.bytes && hashFile(file) === entry.sha256, "seed bytes differ: " + entry.file);
    const info = entry.file.endsWith(".y4m") ? codec.inspectVideo(b) : codec.inspectAudio(b);
    for (const [key, value] of Object.entries(info)) check(entry[key] === value, "seed metadata differs: " + entry.file + "/" + key);
  }
  return manifest;
}
function ownedFile(root, relative) {
  check(!path.isAbsolute(relative) && relative.split(/[\\/]/).every(p => p && p !== "." && p !== ".."), "invalid generated member");
  const absolute = path.join(root, relative);
  check(fs.realpathSync(absolute) === absolute, "symlinked benchmark member: " + relative);
  check(regular(absolute).nlink === 1, "linked benchmark member: " + relative);
  return absolute;
}
function ordinaryDirectory(dir) {
  const s = fs.lstatSync(dir);
  check(s.isDirectory() && !s.isSymbolicLink(), "expected ordinary benchmark directory: " + dir);
}
function loadWorkspace(root, o, seeds) {
  ordinaryDirectory(root);
  const manifest = ownedFile(root, "manifest.json");
  check(regular(manifest).size <= MiB, "oversize benchmark manifest");
  const m = JSON.parse(fs.readFileSync(manifest, "utf8"));
  contracts.assertWorkspaceManifest(m, o.profile, codec.specs);
  check(m.seed_manifest_sha256 === hashFile(path.join(seedDirectory, "manifest.json")), "workspace belongs to different seeds");
  for (const name of ["inputs", "negatives"]) {
    const dir = path.join(root, name);
    ordinaryDirectory(dir);
    const names = m[name].map(e => path.basename(e.path)).sort();
    check(JSON.stringify(fs.readdirSync(dir).sort()) === JSON.stringify(names), "unexpected file in " + name);
    for (const e of m[name]) {
      const file = ownedFile(root, e.path);
      check(regular(file).size === e.bytes, "generated length changed: " + e.path);
      const now = fingerprint(file);
      check(now.bytes === e.bytes && now.sha256 === e.sha256, "generated bytes changed: " + e.path);
    }
  }
  check(seeds.files.length === 5, "seed manifest changed");
  return m;
}
function inspectMedia(ffmpeg, ffprobe, file, expected, logs, label) {
  const result = execute(ffprobe, ["-v", "error", "-count_frames", "-show_streams", "-show_format", "-of", "json", file], logs, label + "-probe");
  const info = JSON.parse(result.stdout);
  const observed = contracts.assertMediaInfo(info, expected);
  execute(ffmpeg, ["-hide_banner", "-nostdin", "-v", "error", "-xerror", "-err_detect", "explode", "-threads", "1", "-i", file, "-map", "0:v:0", ...(expected.audio ? ["-map", "0:a:0"] : []), "-f", "null", "-"], logs, label + "-decode");
  return observed;
}
function encodeArgs(sourceArgs, filters, duration, perFileCap, file) {
  return ["-hide_banner", "-nostdin", "-loglevel", "error", "-xerror", "-threads", "1", "-filter_threads", "1", ...sourceArgs,
    "-map", "0:v:0", "-map", "1:a:0", "-vf", filters.join(","),
    "-c:v", "libx264", "-preset", "fast", "-crf", "20", "-bf", "0", "-g", "30", "-threads:v", "1",
    "-c:a", "aac", "-profile:a", "aac_low", "-b:a", "128k", "-ar", "48000", "-ac", "2", "-threads:a", "1",
    "-pix_fmt", "+yuv420p", "-fps_mode:v", "passthrough", "-enc_time_base:v", "1/30000",
    "-color_range", "tv", "-colorspace", "bt709", "-color_trc", "bt709", "-color_primaries", "bt709",
    "-avoid_negative_ts", "disabled", "-use_editlist", "1", "-movflags", "+faststart",
    "-video_track_timescale", "30000", "-movie_timescale", "1000", "-fs", String(perFileCap), "-t", duration.toFixed(3), "-n", file];
}

function prepareSeek(root, o) {
  check(!fs.existsSync(root), "seek needs a fresh --directory to preserve earlier fixtures");
  const env = cleanEnvironment();
  const ffmpeg = tool(o.ffmpeg || "ffmpeg", env), ffprobe = tool(o.ffprobe || "ffprobe", env);
  fs.mkdirSync(root, {mode: 0o700});
  const logs = path.join(root, "generation-logs"), file = path.join(root, "seek-portrait.mp4");
  fs.mkdirSync(logs, {mode: 0o700});
  console.log("Preparing the synthetic 312-second source in " + root);
  const spec = seekFixture();
  const args = encodeArgs(spec.sources, spec.filters, spec.expected.duration_seconds, spec.maxBytes, file);
  execute(ffmpeg, args, logs, "seek-encode", {timeout: 1200000});
  const before = fingerprint(file);
  check(before.bytes > 0 && before.bytes <= spec.maxBytes, "seek output exceeds size cap");
  const probe = execute(ffprobe, ["-v", "error", "-count_frames", "-show_streams", "-show_format",
    "-of", "json", file], logs, "seek-probe", {timeout: 600000});
  const info = JSON.parse(probe.stdout);
  const observed = contracts.assertMediaInfo(info, spec.expected);
  const video = info.streams.find(s => s.codec_type === "video");
  check(video.time_base === "1/30000" && Number(video.start_pts) === 0, "unexpected seek clock");
  // Decode the entire fixture and sample the center of the marker around both boundaries.
  const result = execute(ffmpeg, ["-hide_banner", "-nostdin", "-v", "error", "-xerror", "-err_detect",
    "explode", "-threads", "1", "-i", file, "-map", "0:v:0", "-map", "0:a:0",
    "-vf", spec.measure, "-fps_mode:v", "passthrough", "-f", "null", "-"], logs, "seek-decode",
    {timeout: 600000});
  const markers = validateMarkers(result.stdout);
  check(JSON.stringify(fingerprint(file)) === JSON.stringify(before), "seek input changed during verification");
  check(hashFile(ffmpeg.real_path) === ffmpeg.sha256 && hashFile(ffprobe.real_path) === ffprobe.sha256,
    "generation provider changed");
  const manifest = {schema: "optiflow.seek-fixture.v1", source: {file: path.basename(file), ...before},
    expected: spec.expected, observed, markers, target: spec.target, providers: {ffmpeg, ffprobe},
    native_qualification: false, preview_executed: false};
  writeJson(path.join(root, "manifest.json"), manifest);
  console.log(JSON.stringify({source: file, manifest: path.join(root, "manifest.json"), markers,
    target: spec.target, preview_executed: false}, null, 2));
}

function prepare(root, o) {
  const seeds = seedManifest();
  if (fs.existsSync(root)) return loadWorkspace(root, o, seeds);
  const env = cleanEnvironment(), ffmpeg = tool(o.ffmpeg || "ffmpeg", env), ffprobe = tool(o.ffprobe || "ffprobe", env);
  fs.mkdirSync(path.dirname(root), {recursive: true, mode: 0o700});
  fs.mkdirSync(root, {mode: 0o700});
  const inputs = path.join(root, "inputs"), negatives = path.join(root, "negatives"), logs = path.join(root, "generation-logs");
  for (const dir of [inputs, negatives, logs]) fs.mkdirSync(dir, {mode: 0o700});
  const standard = o.profile === "standard", duration = standard ? 12 : 2, frames = duration * 30;
  const perFileCap = (standard ? 64 : 8) * MiB;
  const entries = [];
  for (const spec of codec.specs) {
    const width = standard ? (spec.name === "portrait-native" ? 720 : 1280) : spec.width;
    const height = standard ? (spec.name === "portrait-native" ? 1280 : 720) : spec.height;
    let filters = ["setsar=1"];
    if (standard && spec.pattern === "wrapper") filters.push("drawbox=x=0:y=0:w=438:h=ih:color=0x162837:t=fill", "drawbox=x=842:y=0:w=438:h=ih:color=0x162837:t=fill");
    if (standard && spec.pattern === "letterbox") filters.push("drawbox=x=0:y=0:w=iw:h=90:color=black:t=fill", "drawbox=x=0:y=630:w=iw:h=90:color=black:t=fill");
    const relative = "inputs/" + spec.name + ".mp4", file = path.join(root, relative);
    const sourceArgs = standard ? ["-f", "lavfi", "-i", "testsrc2=size=" + width + "x" + height + ":rate=30:duration=" + duration,
      "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=" + duration] :
      ["-i", path.join(seedDirectory, spec.name + ".y4m"), "-i", path.join(seedDirectory, "tone.wav")];
    const args = encodeArgs(sourceArgs, filters, duration, perFileCap, file);
    execute(ffmpeg, args, logs, spec.name + "-encode");
    check(fs.statSync(file).size <= perFileCap, "generated output exceeds size cap");
    const expected = {width, height, frames, duration_seconds: duration, audio: true};
    const observed = inspectMedia(ffmpeg, ffprobe, file, expected, logs, spec.name);
    entries.push({path: relative, ...fingerprint(file), expected, observed});
  }
  const original = path.join(inputs, "landscape-motion.mp4"), duplicate = path.join(inputs, "landscape-copy.mp4");
  fs.copyFileSync(original, duplicate, fs.constants.COPYFILE_EXCL);
  const originalStat = fs.statSync(original), duplicateStat = fs.statSync(duplicate);
  check(originalStat.dev !== duplicateStat.dev || originalStat.ino !== duplicateStat.ino, "duplicate must be a separate filesystem object");
  entries.push({path: "inputs/landscape-copy.mp4", ...fingerprint(duplicate), expected: entries[0].expected, observed: entries[0].observed, duplicate_of: "inputs/landscape-motion.mp4"});
  check(new Set(entries.slice(0, 4).map(e => e.sha256)).size === 4 && entries[4].sha256 === entries[0].sha256, "unexpected generated duplicate topology");
  const videoOnly = path.join(negatives, "video-only.mp4");
  execute(ffmpeg, ["-hide_banner", "-nostdin", "-v", "error", "-i", original, "-map", "0:v:0", "-c:v", "copy", "-an", "-movflags", "+faststart", "-n", videoOnly], logs, "video-only-remux");
  const silentExpected = {...entries[0].expected, audio: false};
  const silentObserved = inspectMedia(ffmpeg, ffprobe, videoOnly, silentExpected, logs, "video-only");
  const truncated = path.join(negatives, "truncated.mp4");
  fs.writeFileSync(truncated, fs.readFileSync(original).subarray(0, 256), {flag: "wx", mode: 0o600});
  const rejected = execute(ffprobe, ["-v", "error", "-show_streams", "-of", "json", truncated], logs, "truncated-probe", {allowFailure: true});
  check(rejected.status !== 0, "truncated negative unexpectedly admitted by ffprobe");
  const negativeEntries = [
    {path: "negatives/video-only.mp4", ...fingerprint(videoOnly), observed: silentObserved, purpose: "valid media; outside the current audio-required native MP4 profile"},
    {path: "negatives/truncated.mp4", ...fingerprint(truncated), purpose: "malformed container; ffprobe rejection observed", ffprobe_exit_code: rejected.status}
  ];
  const total = [...entries, ...negativeEntries].reduce((n, e) => n + e.bytes, 0);
  check(total <= (standard ? 256 : 48) * MiB, "generated pack exceeds aggregate size cap");
  check(hashFile(ffmpeg.real_path) === ffmpeg.sha256 && hashFile(ffprobe.real_path) === ffprobe.sha256, "generation provider changed");
  const manifest = {schema: "optiflow.local-video-pack.v1", complete: true, profile: o.profile,
    created_at: new Date().toISOString(), seed_manifest_sha256: hashFile(path.join(seedDirectory, "manifest.json")),
    tools: {ffmpeg, ffprobe}, inputs: entries, negatives: negativeEntries, total_generated_bytes: total,
    duplicate_pair: ["inputs/landscape-motion.mp4", "inputs/landscape-copy.mp4"],
    native_qualification: false, warning: "Synthetic smoke fixtures; generation/decode does not qualify Optiflow native optimization, geometry, replacement, or platform safety."};
  writeJson(path.join(root, "manifest.json"), manifest);
  return loadWorkspace(root, o, seeds);
}
function benchmark(root, o, manifest) {
  check(o.binary, "run requires --binary PATH (Task: OPTIFLOW_BIN=...)");
  const env = cleanEnvironment(), binary = tool(o.binary, env, "--version");
  let ffprobe = null;
  if (o.probe) {
    ffprobe = tool(o.ffprobe || "ffprobe", env);
    check(path.basename(ffprobe.invocation_path) === "ffprobe", "--probe provider must be discoverable as ffprobe");
    env.PATH = path.dirname(ffprobe.invocation_path) + path.delimiter + (env.PATH || "");
  }
  const reports = path.join(root, "reports");
  if (!fs.existsSync(reports)) fs.mkdirSync(reports, {mode: 0o700});
  ordinaryDirectory(reports);
  const runDirectory = fs.mkdtempSync(path.join(reports, "run-")); fs.chmodSync(runDirectory, 0o700);
  const before = Object.fromEntries(manifest.inputs.map(e => [e.path, fingerprint(ownedFile(root, e.path))]));
  const expected = {file_count: 5, total_bytes: manifest.inputs.reduce((n, e) => n + e.bytes, 0),
    duplicate_bytes: manifest.inputs.find(e => e.path === manifest.duplicate_pair[0]).bytes,
    duplicate_paths: manifest.duplicate_pair.map(p => path.join(root, p)),
    inputs: manifest.inputs.map(e => ({path: path.join(root, e.path), bytes: e.bytes,
      width: e.expected.width, height: e.expected.height}))};
  const manifestHashBefore = hashFile(path.join(root, "manifest.json"));
  for (const e of manifest.inputs) check(before[e.path].bytes === e.bytes && before[e.path].sha256 === e.sha256, "input differs from prepared manifest: " + e.path);
  const measurements = [];
  try {
    for (const mode of o.probe ? ["no_probe", "probe"] : ["no_probe"]) {
      const state = path.join(runDirectory, mode + "-state");
      for (const pass of ["fresh_state", "reused_state"]) {
        const label = mode + "-" + pass;
        const args = ["--no-config", "--state-directory", state, "--json", "scan", "--no-follow-symlinks", "--exclude-hidden", "--stay-on-filesystem",
          mode === "probe" ? "--probe" : "--no-probe", path.join(root, "inputs")];
        const result = execute(binary, args, runDirectory, label, {env});
        const observed = contracts.assertScan(JSON.parse(result.stdout), result.status, expected, mode === "probe");
        check(!measurements.some(m => m.run_id === observed.run_id || m.artifact_set_id === observed.artifact_set_id),
          "a previous scan result was replayed");
        check(measurements.length === 0 || observed.duplicate_hash === measurements[0].duplicate_hash,
          "duplicate content hash changed between passes");
        const planArgs = ["--no-config", "--state-directory", state, "--json", "plan", "exact-duplicates", "--run", observed.run_id];
        const planResult = execute(binary, planArgs, runDirectory, label + "-plan", {env});
        const plan = contracts.assertPlan(JSON.parse(planResult.stdout), planResult.status, observed, expected);
        measurements.push({mode, pass, wall_ms: result.elapsed_ms,
          aggregate_input_mib_per_wall_second: expected.total_bytes / MiB / (result.elapsed_ms / 1000),
          ...observed, review_plan: plan});
      }
    }
    loadWorkspace(root, o, seedManifest());
    const after = Object.fromEntries(manifest.inputs.map(e => [e.path, fingerprint(ownedFile(root, e.path))]));
    check(hashFile(path.join(root, "manifest.json")) === manifestHashBefore, "fixture manifest changed during benchmark");
    check(JSON.stringify(before) === JSON.stringify(after), "input bytes or metadata changed during benchmark");
    check(hashFile(binary.real_path) === binary.sha256, "subject executable changed");
    if (ffprobe) check(hashFile(ffprobe.real_path) === ffprobe.sha256, "probe provider changed");
    const report = {schema: "optiflow.local-benchmark.v1", completed_at: new Date().toISOString(),
      subject_binary: binary, probe_provider: ffprobe, helper_checkout: repo,
      platform: {system: os.platform(), architecture: os.arch(), release: os.release(), node: process.version, cpus: os.cpus().length},
      fixture_profile: o.profile, fixture_manifest_sha256: hashFile(path.join(root, "manifest.json")), expected,
      measurements, before, after, inputs_unchanged: true, physical_reclaimed_bytes: null,
      native_qualification: false, optiflow_257_criteria_verified: 0,
      interpretation: "Fresh versus reused SQLite state; OS disk caches are uncontrolled. Aggregate input bytes/wall time is not encoder throughput or bytes actually hashed. Duplicate bytes are logical potential only; no files were removed."};
    writeJson(path.join(runDirectory, "benchmark.json"), report);
    console.log(JSON.stringify({report: path.join(runDirectory, "benchmark.json"), measurements, inputs_unchanged: true}, null, 2));
  } catch (error) {
    writeJson(path.join(runDirectory, "failure.json"), {message: error.message, measurements, native_qualification: false});
    throw new Error(error.message + "\nPartial evidence: " + runDirectory);
  }
}
function main() {
  check(Number(process.versions.node.split(".")[0]) >= 18, "Node 18+ required");
  const options = parse(process.argv.slice(2));
  if (options.command === "help") { console.log(usage); return; }
  const root = rootFor(options);
  // Normalize parent aliases such as macOS /var -> /private/var; retain a symlink check on the chosen root itself.
  fs.mkdirSync(path.dirname(root), {recursive: true, mode: 0o700});
  const actualRoot = path.join(fs.realpathSync(path.dirname(root)), path.basename(root));
  if (options.command === "seek") return prepareSeek(actualRoot, options);
  const manifest = options.command === "run" ? loadWorkspace(actualRoot, options, seedManifest()) : prepare(actualRoot, options);
  if (options.command === "prepare") console.log(JSON.stringify({directory: actualRoot, manifest: path.join(actualRoot, "manifest.json"), inputs: manifest.inputs.map(e => e.path), native_qualification: false}, null, 2));
  else benchmark(actualRoot, options, manifest);
}
try { main(); } catch (error) { console.error("optiflow-bench: " + error.message); process.exitCode = 1; }
