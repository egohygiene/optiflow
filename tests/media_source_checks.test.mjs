import test from "node:test";
import assert from "node:assert/strict";
import {checkHarness, selections} from "../scripts/video-benchmark/source-checks.mjs";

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
