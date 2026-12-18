export default function createBenchmarkContracts() {
  function need(condition, message) { if (!condition) throw new Error(message); }
  function envelope(document, exitCode, command) {
    need(document?.schema === "optiflow.command-result.v1", "unsupported command-result schema");
    need(exitCode === 0 && document.outcome?.exit_code === exitCode && document.outcome?.class === "success", "command did not succeed completely");
    need(document.command === command, "unexpected command identity");
    need(document.coverage?.status === "complete", "benchmark requires complete coverage");
    need(document.result && typeof document.result === "object", "missing domain result");
    return document.result;
  }
  function assertScan(document, exitCode, expected) {
    const report = envelope(document, exitCode, "scan"), s = report.summary;
    need(report.schema_version === "optiflow.report.v6", "unsupported report schema");
    need(typeof report.run?.run_id === "string" && report.run.run_id.length > 0, "missing run identity");
    need(s?.file_count === expected.file_count && s.total_bytes === expected.total_bytes, "input inventory differs");
    need(s.unreadable_files === 0 && s.unstable_observation_count === 0 && s.hard_link_alias_path_count === 0 && s.unique_object_count === expected.file_count, "unreadable, unstable, or aliased input");
    need(s.exact_duplicate_groups === 1 && report.duplicate_groups?.length === 1, "expected exactly one duplicate group");
    const g = report.duplicate_groups[0], e = g.evidence;
    need(e?.member_count === 2 && e.observed_path_count === 2 && e.identical_size_bytes === expected.duplicate_bytes, "duplicate evidence differs");
    need(typeof e.complete_content_hash === "string" && /^[a-f0-9]{64}$/i.test(e.complete_content_hash), "missing complete content hash");
    need(g.members?.length === 2, "duplicate member count differs");
    const actual = g.members.map(m => {
      need(m.path?.encoding === "utf8" && typeof m.path.value === "string", "expected lossless UTF-8 test path");
      need((m.alias_paths || []).length === 0, "duplicate uses a hard-link alias");
      return m.path.value;
    }).sort();
    need(JSON.stringify(actual) === JSON.stringify([...expected.duplicate_paths].sort()), "wrong files reported as duplicates");
    need(g.reclaimable_bytes === expected.duplicate_bytes && s.reclaimable_bytes === expected.duplicate_bytes, "logical duplicate byte count differs");
    return {run_id: report.run.run_id, summary: s, duplicate_paths: actual};
  }
  function assertPlan(document, exitCode, runId, expected) {
    const plan = envelope(document, exitCode, "plan");
    need(plan.schema_version === "optiflow.plan.v5" && plan.source_run_id === runId, "plan source identity differs");
    need(plan.safety?.mutates_files === false && plan.safety?.requires_explicit_apply === true, "plan does not preserve explicit apply boundary");
    need(plan.summary?.potential_reclaimable_bytes === expected.duplicate_bytes, "plan logical byte count differs");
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
  return {assertScan, assertPlan, assertMediaInfo};
}
