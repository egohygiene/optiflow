import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import {createHash} from "node:crypto";
import createSeedCodec from "../scripts/video-benchmark/seeds.mjs";
import createBenchmarkContracts from "../scripts/video-benchmark/contracts.mjs";

const codec = createSeedCodec(), contracts = createBenchmarkContracts();
const expected = {file_count: 5, total_bytes: 1234, duplicate_bytes: 200, duplicate_paths: ["/test/a.mp4", "/test/a-copy.mp4"]};
const clone = value => JSON.parse(JSON.stringify(value));
function scan() {
  return {schema: "optiflow.command-result.v1", command: "scan", outcome: {exit_code: 0, class: "success"}, coverage: {status: "complete"},
    result: {schema_version: "optiflow.report.v6", run: {run_id: "r1"},
      summary: {file_count: 5, total_bytes: 1234, unreadable_files: 0, unstable_observation_count: 0, hard_link_alias_path_count: 0, unique_object_count: 5, exact_duplicate_groups: 1, reclaimable_bytes: 200},
      duplicate_groups: [{evidence: {member_count: 2, observed_path_count: 2, identical_size_bytes: 200, complete_content_hash: "a".repeat(64)},
        members: expected.duplicate_paths.map(value => ({path: {encoding: "utf8", value}, alias_paths: []})), reclaimable_bytes: 200}]}};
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
  assert.equal(contracts.assertScan(scan(), 0, expected).run_id, "r1");
  const partial = scan(); partial.coverage.status = "partial";
  assert.throws(() => contracts.assertScan(partial, 0, expected));
  assert.throws(() => contracts.assertScan(scan(), 3, expected));
  const changed = scan(); changed.result.summary.total_bytes++;
  assert.throws(() => contracts.assertScan(changed, 0, expected));
});
test("wrong duplicate paths, aliased objects, and unsupported report schemas fail", () => {
  const wrong = scan(); wrong.result.duplicate_groups[0].members[0].path.value = "/wrong.mp4";
  assert.throws(() => contracts.assertScan(wrong, 0, expected));
  const alias = scan(); alias.result.summary.hard_link_alias_path_count = 1;
  assert.throws(() => contracts.assertScan(alias, 0, expected));
  const future = scan(); future.result.schema_version = "future";
  assert.throws(() => contracts.assertScan(future, 0, expected));
});
test("review plans must retain the exact source run and explicit apply boundary", () => {
  const p = {schema: "optiflow.command-result.v1", command: "plan", outcome: {exit_code: 0, class: "success"}, coverage: {status: "complete"},
    result: {schema_version: "optiflow.plan.v5", source_run_id: "r1", plan_id: "p1", safety: {mutates_files: false, requires_explicit_apply: true}, summary: {potential_reclaimable_bytes: 200}}};
  assert.equal(contracts.assertPlan(p, 0, "r1", expected).mutates_files, false);
  const mutation = clone(p); mutation.result.safety.mutates_files = true;
  assert.throws(() => contracts.assertPlan(mutation, 0, "r1", expected));
  assert.throws(() => contracts.assertPlan(p, 0, "another-run", expected));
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
