import test from "node:test";
import assert from "node:assert/strict";
import {builtBinary, checkHarness, selections, verifyQuick} from "../scripts/video-benchmark/source-checks.mjs";

test("local evidence requires the selected regressions, not just exit zero", () => {
  for (const [, , names] of selections) {
    const summary = "test result: ok. " + names.length + " passed; 0 failed; 0 ignored; 0 measured; 9 filtered out";
    const lines = names.map(name => "test module::" + name + " ... ok");
    const good = [...lines, summary].join("\r\n");
    assert.equal(checkHarness(good, names), names.length);
    for (const bad of ["", summary, good.replace(names[0], "another_test"),
      good.replace("0 ignored", "1 ignored"), good.replace("ok.", "FAILED."),
      good + "\n" + summary, good + "\n" + lines[0], summary.replace(/\d+ passed/, "0 passed")]) {
      assert.throws(() => checkHarness(bad, names));
    }
  }
});

test("require the selected Cargo binary and successful finish", () => {
  const one = JSON.stringify({reason:"compiler-artifact", target:{name:"optiflow",kind:["bin"]},
    profile:{test:false}, executable:"/tmp/build space/optiflow"});
  const end = JSON.stringify({reason:"build-finished",success:true});
  assert.equal(builtBinary([one,end].join("\n")), "/tmp/build space/optiflow");
  for (const lines of [[one], [one,one,end], [end], [one.replace('"test":false','"test":true'),end]]) {
    assert.throws(() => builtBinary(lines.join("\n")));
  }
});

test("tie all four measured passes to retained evidence and actual builds", () => {
  const binary = "a".repeat(64), manifest = "b".repeat(64);
  const rows = Array.from({length:4}, (_,i) => ({
    mode:i < 2 ? "no_probe" : "probe", pass:i % 2 ? "reused_state" : "fresh_state",
    wall_ms:5, run_id:"id"+i, artifact_set_id:"set"+i, duplicate_hash:"same",
    review_plan:{plan_id:"p"+i,mutates_files:false,summary:{action_count:1}},
  }));
  const record = {schema:"optiflow.local-benchmark.v1",fixture_profile:"quick",inputs_unchanged:true,
    subject_binary:{sha256:binary},fixture_manifest_sha256:manifest,measurements:rows,
    expected:{file_count:5,duplicate_paths:["a","b"]},native_qualification:false,physical_reclaimed_bytes:null};
  const summary = {inputs_unchanged:true,measurements:rows};
  assert.equal(verifyQuick(summary, record, binary, manifest).length, 4);
  for (const bad of [
    r => r.measurements.pop(), r => r.measurements[1].run_id = "id0",
    r => r.measurements[1].artifact_set_id = "set0", r => r.measurements[2].mode = "no_probe",
    r => r.measurements[3].review_plan.mutates_files = true, r => r.native_qualification = true,
    r => r.subject_binary.sha256 = manifest, r => r.fixture_manifest_sha256 = binary,
    r => r.measurements[0].wall_ms = 0, r => r.physical_reclaimed_bytes = 100,
  ]) {
    const changed = JSON.parse(JSON.stringify(record));
    bad(changed);
    assert.throws(() => verifyQuick({...summary,measurements:changed.measurements},changed,binary,manifest));
  }
  assert.throws(() => verifyQuick({...summary,measurements:[]},record,binary,manifest));
});
