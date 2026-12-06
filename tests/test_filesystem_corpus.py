"""Prove resource gates fail closed without allocating large test data."""
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import time
import unittest
from unittest import mock

SPEC = importlib.util.spec_from_file_location("filesystem_corpus", Path(__file__).resolve().parents[1] / "scripts/filesystem-corpus.py")
CORPUS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CORPUS)


class CorpusBudgets(unittest.TestCase):
    def invoke(self, code, **overrides):
        budget = dict(memory_bytes=256 * 1024 * 1024, file_bytes=65536,
                      workspace_bytes=65536, evidence_bytes=65536, case_seconds=5)
        budget.update(overrides)
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            work = root / "work"
            evidence = root / "evidence"
            work.mkdir()
            evidence.mkdir()
            return CORPUS.run_bounded([sys.executable, "-c", code], work,
                                      evidence / "test.log", budget,
                                      time.monotonic() + 5, evidence)

    def test_normal_child_finishes(self):
        self.assertIn("elapsed_seconds", self.invoke("print('bounded')"))

    def test_deadline_kills_child(self):
        with self.assertRaisesRegex(RuntimeError, "wall_time_budget"):
            self.invoke("import time; time.sleep(5)", case_seconds=0.05)

    def test_memory_limit_is_inherited(self):
        with self.assertRaisesRegex(RuntimeError, "test_exit_|memory_budget"):
            self.invoke("import time; data = bytearray(512 * 1024 * 1024); time.sleep(1)")

    def test_per_file_limit_is_enforced(self):
        with self.assertRaisesRegex(RuntimeError, "test_exit_42"):
            # Explicit, unbuffered writes surface RLIMIT_FSIZE in the child.
            # SIGXFSZ is ignored so the child can identify EFBIG, and a
            # syntax or unrelated child failure cannot satisfy this proof.
            self.invoke(
                "import errno, os, signal, sys\n"
                "signal.signal(signal.SIGXFSZ, signal.SIG_IGN)\n"
                "with open(os.path.join(os.environ[\"TMPDIR\"], \"large\"), \"wb\", buffering=0) as output:\n"
                "    try:\n"
                "        for _ in range(8):\n"
                "            output.write(b\"x\" * 1024)\n"
                "    except OSError as error:\n"
                "        if error.errno == errno.EFBIG:\n"
                "            sys.exit(42)\n"
                "        raise\n",
                file_bytes=1024,
            )

    def test_aggregate_workspace_limit_is_enforced(self):
        with self.assertRaisesRegex(RuntimeError, "workspace_budget"):
            self.invoke("import os; open(os.environ['TMPDIR'] + '/data', 'wb').write(b'x' * 256)", workspace_bytes=128)

    def test_evidence_limit_is_enforced(self):
        with self.assertRaisesRegex(RuntimeError, "evidence_budget"):
            self.invoke("print('x' * 256)", evidence_bytes=128)

    def test_duplicate_fixture_ids_are_rejected(self):
        with self.assertRaisesRegex(ValueError, "duplicate corpus fixture ID"):
            CORPUS.generated_index({"cases": [{"id": "duplicate"}] * 2})

    def test_exited_group_permission_refusal_does_not_mask_result(self):
        process = mock.Mock(pid=12345)
        process.poll.return_value = 0
        with mock.patch.object(CORPUS.sys, "platform", "darwin"), \
             mock.patch.object(CORPUS, "resident_bytes", return_value=0), \
             mock.patch.object(CORPUS.os, "killpg", side_effect=PermissionError):
            CORPUS.stop_group(process)
        process.wait.assert_called_once()

    def test_live_group_permission_refusal_fails_closed(self):
        process = mock.Mock(pid=12345)
        process.poll.return_value = None
        with mock.patch.object(CORPUS.sys, "platform", "darwin"), \
             mock.patch.object(CORPUS.os, "killpg", side_effect=PermissionError):
            with self.assertRaises(PermissionError):
                CORPUS.stop_group(process)

    def test_remaining_group_permission_refusal_fails_closed(self):
        process = mock.Mock(pid=12345)
        process.poll.return_value = 0
        with mock.patch.object(CORPUS.sys, "platform", "darwin"), \
             mock.patch.object(CORPUS, "resident_bytes", return_value=4096), \
             mock.patch.object(CORPUS.os, "killpg", side_effect=PermissionError):
            with self.assertRaises(PermissionError):
                CORPUS.stop_group(process)



class CorpusExecutableBinding(unittest.TestCase):
    def build(self, include_product=True, ambiguous=False):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            product = root / "optiflow"
            product.write_bytes(b"synthetic compiler-artifact placeholder; never executed")
            other = root / "other-optiflow"
            other.write_bytes(b"second synthetic artifact; never executed")
            events = [
                {"reason": "compiler-artifact", "executable": str(root / "library-tests"),
                 "profile": {"test": True}, "target": {"name": "optiflow", "kind": ["lib"]}},
                {"reason": "compiler-artifact", "executable": str(root / "cli-tests"),
                 "profile": {"test": True}, "target": {"name": "cli_outcomes", "kind": ["test"]}},
            ]
            if include_product:
                events.append({"reason": "compiler-artifact", "executable": str(product),
                               "profile": {"test": False}, "target": {"name": "optiflow", "kind": ["bin"]}})
            if ambiguous:
                events.append({"reason": "compiler-artifact", "executable": str(other),
                               "profile": {"test": False}, "target": {"name": "optiflow", "kind": ["bin"]}})

            def emit_artifacts(_command, *, stdout, **_options):
                for event in events:
                    stdout.write((json.dumps(event) + "\n").encode())

            with mock.patch.object(CORPUS, "ROOT", root), \
                    mock.patch.object(CORPUS.subprocess, "run", side_effect=emit_artifacts):
                binaries = CORPUS.build_tests()
            return binaries, str(product), str(root / "cli-tests")

    def test_product_artifact_is_distinct_from_test_harnesses(self):
        binaries, product, cli_tests = self.build()
        self.assertEqual(binaries["bin:optiflow"], product)
        self.assertEqual(binaries["cli_outcomes"], cli_tests)
        self.assertNotEqual(binaries["bin:optiflow"], binaries["lib"])

    def test_test_artifacts_cannot_stand_in_for_the_product(self):
        with self.assertRaisesRegex(RuntimeError, "missing regular Cargo-built"):
            self.build(include_product=False)

    def test_ambiguous_product_artifacts_fail_closed(self):
        with self.assertRaisesRegex(RuntimeError, "ambiguous Cargo-built"):
            self.build(ambiguous=True)

if __name__ == "__main__":
    unittest.main()
