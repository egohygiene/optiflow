// Optional local evidence capture. --benchmark selects the synthetic quick pack.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import {builtBinary, checkHarness, selections, verifyQuick} from "./video-benchmark/source-checks.mjs";

const benchmark = process.argv.length === 3 && process.argv[2] === "--benchmark";
if (!benchmark && process.argv.length !== 2) throw Error("Only --benchmark is supported");
const cwd = fs.realpathSync(fileURLToPath(new URL("../", import.meta.url)));
const cache = process.env.XDG_CACHE_HOME || path.join(cwd, ".cache");
if (!path.isAbsolute(cache)) throw Error("XDG_CACHE_HOME must be absolute");
const parent = path.join(cache, "optiflow", "source-checks");
fs.mkdirSync(parent, {recursive: true, mode: 0o700});
const dir = fs.mkdtempSync(path.join(parent, "run-"));
const report = {
  schema: "optiflow.local-source-checks.v1", started: new Date().toISOString(),
  host: [os.platform(), os.release(), os.arch()], commands: [],
  source_checks_passed: false, native_qualification: false, criteria_verified: 0
};
console.log("Local verification logs: " + dir);
function save(name, value) {
  fs.writeFileSync(path.join(dir, name), value, {mode: 0o600, flag: "wx"});
}
function run(id, program, ...args) {
  console.log("Checking " + id);
  const started = Date.now();
  const result = spawnSync(program, args, {
    cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"],
    timeout: 30 * 60_000, maxBuffer: 16 * 1024 * 1024,
    env: {...process.env, CARGO_TERM_COLOR: "never", RUST_TEST_NOCAPTURE: "0"}
  });
  const record = {id, program, args, status: result.status, signal: result.signal,
    elapsed_ms: Date.now() - started, error: result.error?.code || null};
  report.commands.push(record);
  save(id + ".stdout.txt", result.stdout || "");
  save(id + ".stderr.txt", result.stderr || "");
  if (result.error || result.signal || result.status !== 0) throw Error(id + " failed");
  return result.stdout;
}
function revision(tag) {
  const sha = run(tag + "-revision", "git", "rev-parse", "--verify", "HEAD").trim();
  if (!/^(?:[a-f0-9]{40}|[a-f0-9]{64})$/.test(sha)) throw Error("Missing Git revision");
  if (run(tag + "-status", "git", "status", "--porcelain=v1", "--untracked-files=all").trim()) {
    throw Error("Use a clean checkout to attribute results to the recorded commit");
  }
  return sha;
}
function runBenchmark() {
  const binary = builtBinary(run("binary", "cargo", "build", "--locked", "--bin", "optiflow",
    "--message-format=json"));
  const hash = file => createHash("sha256").update(fs.readFileSync(file)).digest("hex");
  const pin = hash(binary);
  const pack = path.join(fs.realpathSync(dir), "synthetic pack");
  const summary = JSON.parse(run("quick", process.execPath, "scripts/optiflow-bench.mjs",
    "quick", "--directory", pack, "--binary", binary, "--probe"));
  const reports = path.join(pack, "reports");
  const entries = fs.readdirSync(reports);
  if (entries.length !== 1 || !entries[0].startsWith("run-")) throw Error("Unexpected report inventory");
  const file = path.join(reports, entries[0], "benchmark.json");
  if (summary.report !== file || fs.realpathSync(file) !== file || fs.statSync(file).size > 1024 * 1024 ||
      hash(binary) !== pin) throw Error("Benchmark path or executable changed");
  const record = JSON.parse(fs.readFileSync(file, "utf8"));
  report.benchmark = {file, binary_sha256:pin, report_sha256:hash(file),
    measurements:verifyQuick(summary, record, pin, hash(path.join(pack, "manifest.json")))};
}
try {
  report.revision = revision("before");
  report.rustc = run("rustc", "rustc", "--version", "--verbose").trim();
  report.cargo = run("cargo", "cargo", "--version").trim();
  run("build", "cargo", "build", "--locked", "--all-targets");
  for (const [name, selection, required] of selections) {
    const text = run(name, "cargo", "test", "--locked", ...selection,
      "--", "--format", "pretty", "--color", "never");
    report.commands.at(-1).passed = checkHarness(text, required);
  }
  run("benchmark-tests", process.execPath, "--test",
      "tests/video_benchmark.test.mjs", "tests/media_source_checks.test.mjs");
  if (benchmark) runBenchmark();
  if (report.revision !== revision("after")) throw Error("Source revision changed");
  report.source_checks_passed = true;
} catch (error) {
  report.failure = error.message;
  console.error(error.message + ". Inspect " + dir);
  process.exitCode = 1;
} finally {
  save("result.json", JSON.stringify(report, null, 2) + "\n");
}
