import {seekFixture, validateMarkers} from "../scripts/video-benchmark/seek.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import createSeedCodec from "../scripts/video-benchmark/seeds.mjs";
import createBenchmarkContracts from "../scripts/video-benchmark/contracts.mjs";

const codec = createSeedCodec(), contracts = createBenchmarkContracts();
const clone = value => JSON.parse(JSON.stringify(value));
const files = ["a.mp4", "a-copy.mp4", "one title.mp4", "作品.mp4", "z.mp4"];
const expected = {
  file_count: 5, total_bytes: 1234, duplicate_bytes: 200, duplicate_paths: ["/test/a.mp4", "/test/a-copy.mp4"],
  inputs: files.map((name, i) => ({path: "/test/" + name, bytes: [200, 200, 300, 400, 134][i], width: 128, height: 72}))
};
const native = value => ({encoding: "utf8", value});
const evidence = {member_count: 2, observed_path_count: 2, identical_size_bytes: 200,
  algorithm: "blake3-256", complete_content_hash: "a".repeat(64)};
function scan(probe = false) {
  const observations = expected.inputs.map((input, i) => ({
    run_id: "r1", observation_id: "obs-" + i, path: native(input.path), size_bytes: input.bytes,
    status: "analyzed", media_kind: "video", evidence_validity: "current",
    content_hash: i < 2 ? evidence.complete_content_hash : null, hash_algorithm: i < 2 ? evidence.algorithm : null,
    media: probe ? {streams: [
      {codec_type: "video", codec_name: "h264", width: input.width, height: input.height},
      {codec_type: "audio", codec_name: "aac", sample_rate: 48000, channels: 2}
    ]} : null
  }));
  return {schema: "optiflow.command-result.v1", command: "scan", outcome: {exit_code: 0, class: "success"}, coverage: {status: "complete"},
    result: {schema_version: "optiflow.report.v6", run: {run_id: "r1", artifact_set_id: "set1", options: {probe_media: probe}},
      observations, summary: {file_count: 5, media_files: 5, unsupported_files: 0, total_bytes: 1234, unreadable_files: 0,
        unstable_observation_count: 0, hard_link_alias_path_count: 0, unique_object_count: 5, exact_duplicate_groups: 1,
        exact_duplicate_files: 2, reclaimable_bytes: 200},
      duplicate_groups: [{group_id: "g1", evidence: clone(evidence), members: expected.duplicate_paths.map((value, i) =>
        ({path: native(value), observation_id: "obs-" + i, alias_paths: []})), reclaimable_bytes: 200}]}};
}
function plan() {
  return {schema: "optiflow.command-result.v1", command: "plan", outcome: {exit_code: 0, class: "success"},
    coverage: {status: "complete"}, result: {schema_version: "optiflow.plan.v5", mode: "exact_duplicates_review",
      source_run_id: "r1", source_artifact_set_id: "set1", plan_id: "p1",
      safety: {mutates_files: false, requires_explicit_apply: true},
      summary: {action_count: 1, candidate_file_count: 1, potential_reclaimable_bytes: 200},
      actions: [{action_id: "a1", classification: "exact", proposed_operation: "review_and_select", keep_alias_paths: [],
        keep_path: native(expected.duplicate_paths[1]), candidate_paths: [native(expected.duplicate_paths[0])],
        potential_reclaimable_bytes: 200, evidence: clone(evidence), preconditions: expected.duplicate_paths.map(name =>
          ({path: native(name), expected_size_bytes: 200, expected_complete_content_hash: evidence.complete_content_hash}))}]}};
}
function media() {
  return {streams: [
    {codec_type: "video", codec_name: "h264", pix_fmt: "yuv420p", width: 128, height: 72,
      sample_aspect_ratio: "1:1", field_order: "progressive", avg_frame_rate: "30/1", nb_read_frames: "60",
      color_range: "tv", color_space: "bt709", color_transfer: "bt709", color_primaries: "bt709", duration: "2.000"},
    {codec_type: "audio", codec_name: "aac", profile: "LC", sample_rate: "48000", channels: 2, duration: "2.000"}
  ]};
}
const mediaExpected = {width: 128, height: 72, frames: 60, duration_seconds: 2, audio: true};

test("four deterministic Y4M seeds contain exactly 60 complete progressive frames", () => {
  for (const spec of codec.specs) {
    const bytes = codec.video(spec), info = codec.inspectVideo(bytes);
    assert.equal(info.width, spec.width); assert.equal(info.height, spec.height);
    assert.equal(info.frames, 60); assert.equal(info.duration_seconds, 2);
    assert.deepEqual(codec.video(spec), bytes);
  }
});
test("checked-in seed bytes and generator match the hash manifest", () => {
  const root = new URL("../examples/benchmark-videos/seeds/", import.meta.url);
  const manifest = JSON.parse(fs.readFileSync(new URL("manifest.json", root), "utf8"));
  const sha = bytes => createHash("sha256").update(bytes).digest("hex");
  for (const entry of manifest.files) {
    const actual = fs.readFileSync(new URL(entry.file, root));
    const generated = entry.file.endsWith(".y4m") ? codec.video(codec.specs.find(s => s.name + ".y4m" === entry.file)) : codec.audio();
    assert.equal(actual.length, entry.bytes); assert.equal(sha(actual), entry.sha256);
    assert.deepEqual(actual, Buffer.from(generated));
  }
  assert.equal(sha(fs.readFileSync(new URL(manifest.generator, new URL("../", import.meta.url)))), manifest.generator_sha256);
});
test("truncated frames and damaged delimiters cannot pass as complete video", () => {
  const bytes = codec.video(codec.specs[0]);
  assert.throws(() => codec.inspectVideo(bytes.subarray(0, bytes.length - 1)));
  const damaged = bytes.slice(); damaged[damaged.indexOf(10) + 1] = 0;
  assert.throws(() => codec.inspectVideo(damaged));
  assert.throws(() => codec.video({...codec.specs[0], width: 127}));
  assert.throws(() => codec.video({...codec.specs[0], frames: 1801}));
});
test("WAV duration, stereo alignment, and byte rate are checked", () => {
  const bytes = codec.audio(), info = codec.inspectAudio(bytes);
  assert.equal(info.samples, 96000); assert.equal(info.channels, 2); assert.equal(info.sample_rate, 48000);
  assert.throws(() => codec.inspectAudio(bytes.subarray(0, bytes.length - 1)));
  const damaged = bytes.slice(); new DataView(damaged.buffer).setUint32(28, 1, true);
  assert.throws(() => codec.inspectAudio(damaged));
});
test("known independent duplicates are accepted only with complete inventory", () => {
  assert.equal(contracts.assertScan(scan(), 0, expected, false).run_id, "r1");
  const partial = scan(); partial.coverage.status = "partial";
  assert.throws(() => contracts.assertScan(partial, 0, expected, false));
  assert.throws(() => contracts.assertScan(scan(), 3, expected, false));
  const changed = scan(); changed.result.summary.total_bytes++;
  assert.throws(() => contracts.assertScan(changed, 0, expected, false));
});
test("wrong duplicate paths, aliased objects, and unsupported report schemas fail", () => {
  const wrong = scan(); wrong.result.duplicate_groups[0].members[0].path.value = "/wrong.mp4";
  assert.throws(() => contracts.assertScan(wrong, 0, expected, false));
  const alias = scan(); alias.result.summary.hard_link_alias_path_count = 1;
  assert.throws(() => contracts.assertScan(alias, 0, expected, false));
  const future = scan(); future.result.schema_version = "future";
  assert.throws(() => contracts.assertScan(future, 0, expected, false));
});
test("totals alone cannot hide missing or mismatched file and stream evidence", () => {
  const inspected = scan(true);
  assert.equal(contracts.assertScan(inspected, 0, expected, true).artifact_set_id, "set1");
  for (const mutate of [
    r => { r.observations = []; },
    r => { r.observations[3].path = r.observations[2].path; },
    r => { r.observations[1].content_hash = "b".repeat(64); },
    r => { r.observations[0].observation_id = "other"; },
    r => { delete r.observations[0].observation_id; delete r.duplicate_groups[0].members[0].observation_id; },
    r => { r.observations[1].observation_id = r.duplicate_groups[0].members[1].observation_id = "obs-0"; },
    r => { r.observations[4].observation_id = " "; },
    r => { delete r.duplicate_groups[0].group_id; },
    r => { r.observations[4].size_bytes++; },
    r => { r.observations[2].media = null; },
    r => { r.observations[0].media.streams[1].sample_rate = 44100; },
    r => { r.observations[2].media.streams[0].height++; },
    r => { r.run.options.probe_media = false; }
  ]) {
    const bad = clone(inspected);
    mutate(bad.result);
    assert.throws(() => contracts.assertScan(bad, 0, expected, true));
  }
});
test("review plans must bind both file preconditions and one action to the exact scan", () => {
  const observed = contracts.assertScan(scan(), 0, expected, false);
  assert.equal(contracts.assertPlan(plan(), 0, observed, expected).mutates_files, false);
  for (const mutate of [
    p => { p.safety.mutates_files = true; },
    p => { p.source_run_id = "other"; },
    p => { p.source_artifact_set_id = "other-set"; },
    p => { delete p.plan_id; },
    p => { p.actions[0].action_id = " "; },
    p => { p.actions[0].evidence.member_count = 3; },
    p => { p.actions = []; },
    p => { p.actions[0].proposed_operation = "delete"; },
    p => { p.actions[0].candidate_paths[0].value = "/other.mp4"; },
    p => { p.actions[0].preconditions.pop(); },
    p => { p.actions[0].preconditions[1].expected_complete_content_hash = "c".repeat(64); },
    p => { p.actions[0].evidence.complete_content_hash = "d".repeat(64); }
  ]) {
    const bad = plan();
    mutate(bad.result);
    assert.throws(() => contracts.assertPlan(bad, 0, observed, expected));
  }
});
test("generation requires decoded frame count, geometry, color, and audio evidence", () => {
  assert.equal(contracts.assertMediaInfo(media(), mediaExpected).frames, 60);
  const short = media(); short.streams[0].nb_read_frames = "59";
  assert.throws(() => contracts.assertMediaInfo(short, mediaExpected));
  const noAudio = media(); noAudio.streams.pop();
  assert.throws(() => contracts.assertMediaInfo(noAudio, mediaExpected));
  const wrongColor = media(); wrongColor.streams[0].color_transfer = "unknown";
  assert.throws(() => contracts.assertMediaInfo(wrongColor, mediaExpected));
});

test("long source has an independently observed dark-to-bright and bright-to-dark boundary", () => {
  const capture = [
    "frame:0    pts:8999000 pts_time:299.967", "lavfi.signalstats.YAVG=16",
    "frame:1    pts:9000000 pts_time:300", "lavfi.signalstats.YAVG=234.95",
    "frame:2    pts:9299000 pts_time:309.967", "lavfi.signalstats.YAVG=235",
    "frame:3    pts:9300000 pts_time:310", "lavfi.signalstats.YAVG=16"
  ].join("\n");
  const markers = validateMarkers(capture);
  assert.equal(markers[2].frame - markers[1].frame + 1, 300);
  assert.equal(markers[3].pts - markers[1].pts, 300000);
  assert.throws(() => validateMarkers(capture.replace("8999000", "9000000")));
  assert.throws(() => validateMarkers(capture.replace("234.95", "16")));
  assert.throws(() => validateMarkers(capture.replace("YAVG=235", "YAVG=16")));
  assert.throws(() => validateMarkers(capture.replace("YAVG=16", "YAVG=225")));
  assert.throws(() => validateMarkers(capture.slice(0, capture.lastIndexOf("\n"))));
  assert.throws(() => validateMarkers(capture + "\n" + capture));
  const spec = seekFixture();
  assert.equal(spec.expected.frames / 30, spec.expected.duration_seconds);
  assert.equal(spec.target.first_audio_sample / 48000, markers[1].pts / 30000);
  assert.equal(spec.target.audio_sample_count / 48000, spec.target.frame_count / 30);
});

function pack(profile = "quick") {
  const standard = profile === "standard", duration_seconds = standard ? 12 : 2;
  const inputs = codec.specs.map((spec, i) => {
    const shape = {width: standard ? (i === 2 ? 720 : 1280) : spec.width,
      height: standard ? (i === 2 ? 1280 : 720) : spec.height,
      frames: duration_seconds * 30, duration_seconds, audio: true};
    return {path: "inputs/" + spec.name + ".mp4", expected: shape, observed: {...shape},
      bytes: 1000, sha256: String(i).repeat(64)};
  });
  inputs.push({...clone(inputs[0]), path: "inputs/landscape-copy.mp4", duplicate_of: inputs[0].path});
  const negatives = ["video-only", "truncated"].map((name, i) => ({
    path: "negatives/" + name + ".mp4", sha256: String(i + 4).repeat(64), bytes: 256}));
  return {schema: "optiflow.local-video-pack.v1", complete: true, native_qualification: false, profile,
    inputs, negatives, duplicate_pair: [inputs[0].path, inputs[4].path], total_generated_bytes: 5512};
}

test("replay binds the inventory to the requested profile and exact generated paths", () => {
  for (const profile of ["quick", "standard"]) {
    const m = pack(profile);
    contracts.assertWorkspaceManifest(m, profile, codec.specs);
    for (const corrupt of [
      x => x.inputs[0].path = "elsewhere/landscape-motion.mp4",
      x => x.inputs[1].path = x.inputs[2].path,
      x => x.negatives[0].path = "../video-only.mp4",
      x => x.negatives.pop(),
      x => x.inputs[1].observed.frames--,
      x => x.inputs[3].expected.width++,
      x => x.total_generated_bytes--,
      x => x.inputs[4].sha256 = "a".repeat(64),
      x => x.inputs[3].sha256 = x.inputs[1].sha256,
      x => x.inputs[4].duplicate_of = x.inputs[2].path,
      x => x.duplicate_pair[0] = x.duplicate_pair[1],
      x => x.duplicate_pair[0] = x.inputs[1].path,
      x => x.native_qualification = true,
      x => x.profile = profile === "quick" ? "standard" : "quick"
    ]) {
      const copy = clone(m);
      corrupt(copy);
      assert.throws(() => contracts.assertWorkspaceManifest(copy, profile, codec.specs));
    }
  }
});

test("a repeated expected duplicate cannot match a scan of two different members", () => {
  const bad = {...expected, duplicate_paths: [expected.duplicate_paths[0], expected.duplicate_paths[0]]};
  assert.throws(() => contracts.assertScan(scan(), 0, bad, false));
});

test("local replay refuses linked members and redirected report directories", {skip: process.platform === "win32"}, t => {
  const repo = fileURLToPath(new URL("../", import.meta.url));
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), "optiflow pack "));
  t.after(() => fs.rmSync(temp, {recursive: true, force: true}));
  const dir = path.join(temp, "作品");
  for (const name of ["inputs", "negatives"]) fs.mkdirSync(path.join(dir, name), {recursive: true});
  const manifest = pack();
  const digest = data => createHash("sha256").update(data).digest("hex");
  manifest.seed_manifest_sha256 = digest(fs.readFileSync(path.join(repo, "examples/benchmark-videos/seeds/manifest.json")));
  for (const entry of [...manifest.inputs, ...manifest.negatives]) {
    const bytes = Buffer.alloc(entry.bytes, Number(entry.sha256[0]));
    entry.sha256 = digest(bytes);
    fs.writeFileSync(path.join(dir, entry.path), bytes);
  }
  const file = path.join(dir, "manifest.json");
  fs.writeFileSync(file, JSON.stringify(manifest));
  const run = (...args) => spawnSync(process.execPath,
    ["scripts/optiflow-bench.mjs", ...args, "--directory", dir], {cwd: repo, encoding: "utf8", timeout: 15000});
  const ok = run("prepare");
  assert.equal(ok.status, 0, ok.stderr);
  const other = path.join(temp, "redirect");
  fs.mkdirSync(other);
  fs.symlinkSync(other, path.join(dir, "reports"), "dir");
  const report = run("run", "--binary", process.execPath);
  assert.equal(report.status, 1);
  assert.match(report.stderr, /ordinary benchmark directory/);
  assert.deepEqual(fs.readdirSync(other), []);
  const copy = path.join(dir, manifest.inputs[4].path);
  fs.unlinkSync(copy);
  fs.linkSync(path.join(dir, manifest.inputs[0].path), copy);
  assert.match(run("prepare").stderr, /linked benchmark member/);
  const moved = path.join(temp, "moved.json");
  fs.renameSync(file, moved);
  fs.symlinkSync(moved, file);
  assert.match(run("prepare").stderr, /symlinked benchmark member/);
});
