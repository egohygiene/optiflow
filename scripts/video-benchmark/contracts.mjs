export default function createBenchmarkContracts() {
  function need(condition, message) { if (!condition) throw new Error(message); }
  function hasId(value) { return typeof value === "string" && value.trim().length > 0; }
  function envelope(document, exitCode, command) {
    need(document?.schema === "optiflow.command-result.v1", "unsupported command-result schema");
    need(exitCode === 0 && document.outcome?.exit_code === exitCode && document.outcome?.class === "success", "command did not succeed completely");
    need(document.command === command, "unexpected command identity");
    need(document.coverage?.status === "complete", "benchmark requires complete coverage");
    need(document.result && typeof document.result === "object", "missing domain result");
    return document.result;
  }
  function memberPath(path) {
    need(path?.encoding === "utf8" && typeof path.value === "string", "expected a lossless UTF-8 test path");
    return path.value;
  }
  function samePair(paths, expected) {
    need(Array.isArray(paths) && paths.length === 2 && new Set(paths).size === 2 &&
      expected.duplicate_paths.length === 2 && new Set(expected.duplicate_paths).size === 2 &&
      expected.duplicate_paths.every(p => paths.includes(p)), "wrong duplicate pair");
  }
  function checkProbe(media, input) {
    const streams = media?.streams;
    need(Array.isArray(streams) && streams.length === 2, "probe did not collect both test streams");
    const v = streams.find(s => s.codec_type === "video"), a = streams.find(s => s.codec_type === "audio");
    need(v?.codec_name === "h264" && v.width === input.width && v.height === input.height, "unexpected probed video");
    need(a?.codec_name === "aac" && a.channels === 2 && a.sample_rate === 48000, "unexpected probed audio");
  }
  function assertScan(document, exitCode, expected, probe) {
    const report = envelope(document, exitCode, "scan"), s = report.summary, run = report.run;
    need(report.schema_version === "optiflow.report.v6", "unsupported report schema");
    need(hasId(run?.run_id) && hasId(run.artifact_set_id), "missing run or artifact set identity");
    need(run.options?.probe_media === probe, "selected probe mode differs");
    need(s?.file_count === expected.file_count && s.total_bytes === expected.total_bytes &&
      s.media_files === expected.file_count && s.unsupported_files === 0, "input inventory differs");
    need(s.unreadable_files === 0 && s.unstable_observation_count === 0 &&
      s.hard_link_alias_path_count === 0 && s.unique_object_count === expected.file_count,
      "unreadable, unstable, or aliased input");
    const pending = new Map(expected.inputs.map(i => [i.path, i]));
    const observations = new Map(), ids = new Set();
    need(Array.isArray(report.observations) && report.observations.length === expected.file_count,
      "missing file observations");
    for (const item of report.observations) {
      const name = memberPath(item.path), input = pending.get(name);
      need(input && item.size_bytes === input.bytes && item.run_id === run.run_id, "wrong observation subject");
      need(item.media_kind === "video" && item.status === "analyzed" && item.evidence_validity === "current",
        "test video lacks current analysis");
      need(hasId(item.observation_id) && !ids.has(item.observation_id), "missing or repeated observation identity");
      ids.add(item.observation_id);
      if (probe) checkProbe(item.media, input);
      pending.delete(name);
      observations.set(name, item);
    }
    need(pending.size === 0, "missing observation");
    need(s.exact_duplicate_groups === 1 && s.exact_duplicate_files === 2 && report.duplicate_groups?.length === 1,
      "expected exactly one duplicate pair");
    const group = report.duplicate_groups[0], e = group.evidence;
    need(hasId(group.group_id), "missing duplicate group identity");
    need(e?.member_count === 2 && e.observed_path_count === 2 && e.identical_size_bytes === expected.duplicate_bytes,
      "duplicate evidence differs");
    need(e.algorithm === "blake3-256" && typeof e.complete_content_hash === "string" &&
      /^[a-f0-9]{64}$/.test(e.complete_content_hash), "missing complete content hash");
    need(group.members?.length === 2, "duplicate member count differs");
    const actual = group.members.map(member => {
      const name = memberPath(member.path), item = observations.get(name);
      need(item && item.observation_id === member.observation_id && item.content_hash === e.complete_content_hash &&
        item.hash_algorithm === e.algorithm && item.size_bytes === e.identical_size_bytes, "duplicate observation differs");
      need((member.alias_paths || []).length === 0, "duplicate uses a hard-link alias");
      return name;
    }).sort();
    samePair(actual, expected);
    need(group.reclaimable_bytes === expected.duplicate_bytes && s.reclaimable_bytes === expected.duplicate_bytes,
      "logical duplicate byte count differs");
    return {run_id: run.run_id, artifact_set_id: run.artifact_set_id, summary: s, duplicate_paths: actual,
      duplicate_hash: e.complete_content_hash};
  }
  function assertPlan(document, exitCode, scan, expected) {
    const plan = envelope(document, exitCode, "plan");
    need(plan.schema_version === "optiflow.plan.v5" && plan.source_run_id === scan.run_id &&
      plan.source_artifact_set_id === scan.artifact_set_id, "plan source identity differs");
    need(plan.safety?.mutates_files === false && plan.safety?.requires_explicit_apply === true,
      "plan does not preserve explicit apply boundary");
    need(plan.mode === "exact_duplicates_review" && plan.summary?.action_count === 1 &&
      plan.summary.candidate_file_count === 1 && plan.summary.potential_reclaimable_bytes === expected.duplicate_bytes &&
      plan.actions?.length === 1, "expected one review action for the duplicate");
    const action = plan.actions[0];
    need(hasId(plan.plan_id) && hasId(action.action_id), "missing plan or action identity");
    need(action.classification === "exact" && action.proposed_operation === "review_and_select" &&
      action.candidate_paths?.length === 1 && action.keep_alias_paths?.length === 0, "unexpected action or aliases");
    samePair([memberPath(action.keep_path), memberPath(action.candidate_paths[0])], expected);
    need(action.potential_reclaimable_bytes === expected.duplicate_bytes &&
      action.evidence?.complete_content_hash === scan.duplicate_hash && action.evidence.algorithm === "blake3-256" &&
      action.evidence.member_count === 2 && action.evidence.observed_path_count === 2 &&
      action.evidence.identical_size_bytes === expected.duplicate_bytes, "plan evidence differs from the scan");
    need(action.preconditions?.length === 2, "missing plan preconditions");
    samePair(action.preconditions.map(item => {
      need(item.expected_size_bytes === expected.duplicate_bytes &&
        item.expected_complete_content_hash === scan.duplicate_hash, "plan preconditions differ");
      return memberPath(item.path);
    }), expected);
    return {plan_id: plan.plan_id, summary: plan.summary, mutates_files: false};
  }
  function assertMediaInfo(info, expected) {
    const streams = info?.streams || [], videos = streams.filter(s => s.codec_type === "video"), audios = streams.filter(s => s.codec_type === "audio");
    need(videos.length === 1 && audios.length === (expected.audio ? 1 : 0) && streams.length === videos.length + audios.length, "unexpected MP4 stream inventory");
    const v = videos[0];
    need(v.codec_name === "h264" && v.pix_fmt === "yuv420p", "expected H.264/yuv420p");
    need(v.width === expected.width && v.height === expected.height, "video geometry differs");
    need(v.sample_aspect_ratio === "1:1" && v.field_order === "progressive", "expected square progressive pixels");
    need(v.avg_frame_rate === "30/1" && Number(v.nb_read_frames) === expected.frames, "video frame timing/count differs");
    need(v.color_range === "tv" && v.color_space === "bt709" && v.color_transfer === "bt709" && v.color_primaries === "bt709", "video color metadata differs");
    need(Math.abs(Number(v.duration) - expected.duration_seconds) < 0.05, "video duration differs");
    if (expected.audio) {
      const a = audios[0];
      need(a.codec_name === "aac" && a.profile === "LC" && Number(a.sample_rate) === 48000 && a.channels === 2, "expected stereo 48 kHz AAC-LC");
      need(Math.abs(Number(a.duration) - expected.duration_seconds) < 0.05, "audio duration differs");
    }
    return {width: v.width, height: v.height, frames: Number(v.nb_read_frames), duration_seconds: Number(v.duration), audio: expected.audio};
  }
  // Resolve the contract from the seed definitions before trusting any stored paths or sizes.
  function assertWorkspaceManifest(m, profile, specs) {
    need(m?.schema === "optiflow.local-video-pack.v1" && m.complete === true &&
      ["quick", "standard"].includes(profile) && m.profile === profile && m.native_qualification === false,
    "incomplete or different benchmark workspace; choose a new --directory");
    const standard = profile === "standard", seconds = standard ? 12 : 2, mib = 1024 * 1024;
    const motion = "inputs/landscape-motion.mp4", copy = "inputs/landscape-copy.mp4";
    const expected = new Map(specs.map(s => ["inputs/" + s.name + ".mp4", {
      width: standard ? (s.name === "portrait-native" ? 720 : 1280) : s.width,
      height: standard ? (s.name === "portrait-native" ? 1280 : 720) : s.height,
      frames: seconds * 30, duration_seconds: seconds, audio: true
    }]));
    expected.set(copy, expected.get(motion));
    const negatives = new Set(["negatives/video-only.mp4", "negatives/truncated.mp4"]);
    function inventory(entries, names) {
      need(Array.isArray(entries) && entries.length === names.size &&
        new Set(entries.map(e => e?.path)).size === names.size && entries.every(e => names.has(e.path)),
      "unexpected benchmark inventory");
    }
    inventory(m.inputs, expected);
    inventory(m.negatives, negatives);
    let bytes = 0;
    for (const e of [...m.inputs, ...m.negatives]) {
      need(Number.isSafeInteger(e.bytes) && e.bytes > 0 && e.bytes <= (standard ? 64 : 8) * mib &&
        typeof e.sha256 === "string" && /^[0-9a-f]{64}$/.test(e.sha256), "invalid member identity");
      bytes += e.bytes;
    }
    need(bytes === m.total_generated_bytes && bytes <= (standard ? 256 : 48) * mib,
      "generated pack size differs");
    const byPath = new Map(m.inputs.map(e => [e.path, e]));
    samePair(m.duplicate_pair, {duplicate_paths: [motion, copy]});
    need(byPath.get(copy).bytes === byPath.get(motion).bytes &&
      byPath.get(copy).sha256 === byPath.get(motion).sha256 &&
      new Set(m.inputs.map(e => e.sha256)).size === 4, "unexpected duplicate topology");
    for (const e of m.inputs) {
      const shape = expected.get(e.path);
      need(e.duplicate_of === (e.path === copy ? motion : undefined) &&
        Object.entries(shape).every(([k, v]) => e.expected?.[k] === v) &&
        e.observed?.width === shape.width && e.observed.height === shape.height &&
        e.observed.frames === shape.frames && e.observed.audio === true &&
        Number.isFinite(e.observed.duration_seconds) && Math.abs(e.observed.duration_seconds - seconds) < 0.05,
      "unexpected member profile");
    }
  }
  return {assertScan, assertPlan, assertMediaInfo, assertWorkspaceManifest};
}
