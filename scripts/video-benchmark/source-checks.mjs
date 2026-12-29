// Each Rust test process must run the named regression, even with cached builds.
export const selections = [
  ["geometry", ["--lib", "media_geometry::tests"],
    ["contain_preserves_aspect_and_records_every_padding_edge",
     "reference_case_records_even_crop_and_exact_rounding_distortion",
     "unsupported_sar_rotation_odd_dimensions_and_alignment_refuse",
     "rounding_and_upscaling_require_independent_permissions"]],
  ["geometry-cli", ["--test", "media_geometry_cli"],
    ["public_cli_matches_sdk_and_preserves_the_frozen_request_without_provider_or_state",
     "public_geometry_matrix_covers_portrait_edges_and_letterboxing",
     "public_geometry_matrix_refuses_unapproved_pixel_changes"]],
  ["members", ["--lib", "candidate_artifact::tests"],
    ["exact_member_reads_refuse_growth_and_truncation_within_the_larger_format_cap"]],
  ["preview", ["--lib", "mp4_delivery::preview"],
    ["exact_window_binds_frames_audio_samples_and_original_offset",
     "fractional_frame_overlong_outside_or_nonzero_origin_windows_refuse",
     "preview_argv_is_fixed_seek_and_explicit_lossy_audio_not_an_optimization_recipe",
     "incomplete_shifted_or_wrong_raster_traces_refuse",
     "source_edit_cannot_claim_missing_samples_in_the_five_minute_case",
     "candidate_extent_is_checked_on_the_rebased_clock_with_aac_priming",
     "comparison_planning_and_execution_refuse_an_already_exhausted_shared_deadline"]]
];

export function checkHarness(stdout, required) {
  const lines = stdout.split(/\r?\n/);
  const summaries = lines.filter(line => line.startsWith("test result:"));
  const totals = /^test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured;/.exec(summaries[0] || "");
  const names = lines.flatMap(line => {
    const match = /^test (\S+) \.\.\. ok$/.exec(line);
    return match ? [match[1]] : [];
  });
  if (summaries.length !== 1 || !totals || names.length === 0 ||
      Number(totals[1]) !== names.length || new Set(names).size !== names.length) {
    throw Error("Expected one complete nonempty Rust test suite without skips");
  }
  for (const name of required) {
    if (!names.some(actual => actual.split("::").at(-1) === name)) {
      throw Error("Missing regression: " + name);
    }
  }
  return names.length;
}

// Cargo emits one JSON object per line. An old target/debug binary is not evidence.
export function builtBinary(stdout) {
  const messages = stdout.trim().split(/\r?\n/).map(line => JSON.parse(line));
  const bins = messages.filter(m => m.reason === "compiler-artifact" &&
    m.target?.name === "optiflow" && m.target.kind?.includes("bin") && !m.profile?.test && m.executable);
  if (bins.length !== 1 || messages.at(-1)?.reason !== "build-finished" ||
      messages.at(-1).success !== true) throw Error("Missing unambiguous Optiflow build result");
  return bins[0].executable;
}

export function verifyQuick(summary, report, binaryHash, manifestHash) {
  const rows = report?.measurements;
  if (report?.schema !== "optiflow.local-benchmark.v1" || report.fixture_profile !== "quick" ||
      report.subject_binary?.sha256 !== binaryHash || report.fixture_manifest_sha256 !== manifestHash ||
      !/^[0-9a-f]{64}$/.test(binaryHash) || !/^[0-9a-f]{64}$/.test(manifestHash) ||
      report.expected?.file_count !== 5 || report.expected.duplicate_paths?.length !== 2 ||
      new Set(report.expected.duplicate_paths).size !== 2 || report.inputs_unchanged !== true ||
      summary.inputs_unchanged !== true || report.native_qualification !== false ||
      report.physical_reclaimed_bytes !== null || !Array.isArray(rows) || rows.length !== 4 ||
      JSON.stringify(summary.measurements) !== JSON.stringify(rows)) throw Error("Unbound quick benchmark");
  const runs = new Set(), artifacts = new Set();
  for (const [i, row] of rows.entries()) {
    const plan = row.review_plan;
    if (row.mode !== (i < 2 ? "no_probe" : "probe") ||
        row.pass !== (i % 2 ? "reused_state" : "fresh_state") ||
        !row.run_id || !row.artifact_set_id || runs.has(row.run_id) || artifacts.has(row.artifact_set_id) ||
        !Number.isFinite(row.wall_ms) || row.wall_ms <= 0 ||
        !row.duplicate_hash || row.duplicate_hash !== rows[0].duplicate_hash ||
        !plan?.plan_id || plan.mutates_files !== false || plan.summary?.action_count !== 1) {
      throw Error("Incomplete, repeated or unsafe benchmark pass");
    }
    runs.add(row.run_id);
    artifacts.add(row.artifact_set_id);
  }
  return rows.map(({mode, pass, wall_ms, run_id}) => ({mode, pass, wall_ms, run_id}));
}
