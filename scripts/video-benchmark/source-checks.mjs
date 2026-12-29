// Each Rust test process must run the named regression, even with cached builds.
export const selections = [
  ["geometry", ["--lib", "media_geometry::tests"],
    ["contain_preserves_aspect_and_records_every_padding_edge"]],
  ["geometry-cli", ["--test", "media_geometry_cli"],
    ["public_cli_matches_sdk_and_preserves_the_frozen_request_without_provider_or_state"]],
  ["members", ["--lib", "candidate_artifact::tests"],
    ["exact_member_reads_refuse_growth_and_truncation_within_the_larger_format_cap"]],
  ["preview", ["--lib", "mp4_delivery::preview"],
    ["source_edit_cannot_claim_missing_samples_in_the_five_minute_case",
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
