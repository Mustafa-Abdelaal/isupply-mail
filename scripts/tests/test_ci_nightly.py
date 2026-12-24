"""The Windows and macOS nightly (docs/wayfinder/v1/tickets/03-ci.md), beyond the wiring in test_ci.py.

The workflow's steps are read with test_ci's YAML reader; the change check runs against a fake `gh`.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import test_ci as ci
from test_harness import BASH, FakeRepoCase, clean_env, read, write

INSPECT = ci.REPO / "scripts" / "email" / "inspect_eml.py"
ARABIC = ci.REPO / "fixtures" / "email" / "003-arabic-rfc2047.eml"


class UnitStepTest(unittest.TestCase):
    # T03-AC2
    def test_t03_ac2_windows_and_macos_have_a_step_that_runs_the_unit_tests(self) -> None:
        for label, pred in (("Windows", ci._is_windows), ("macOS", ci._is_macos)):
            with self.subTest(platform=label):
                lines = [line for _, _, _, job in ci.platform_jobs(pred) for line in ci.run_text(job).splitlines()]
                self.assertTrue(
                    [ln for ln in lines
                     if re.search(r"\bscripts/test\b", ln) and not re.search(r"--(e2e|integration)-only\b", ln)],
                    "%s: no step runs the unit tests: %s" % (label, lines),
                )

    # T03-AC2: the unit tests print Arabic through a pipe, and Windows pipes default to cp1252.
    def test_t03_ac2_inspect_tool_writes_utf8_when_stdout_is_not_utf8(self) -> None:
        for args in (["--json"], ["--body"]):
            with self.subTest(args=args):
                result = subprocess.run(
                    [sys.executable, str(INSPECT), str(ARABIC), *args],
                    env=clean_env(PYTHONIOENCODING="cp1252"), timeout=120,
                    stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                )
                self.assertEqual(result.returncode, 0, result.stderr.decode("utf-8", "replace"))
                self.assertRegex(result.stdout.decode("utf-8"), "[\u0600-\u06ff]")


class E2eOnlyTest(FakeRepoCase):
    # T03-AC2
    def test_t03_ac2_e2e_only_runs_the_browser_and_desktop_suites_and_nothing_else(self) -> None:
        result = self.script("test", "--e2e-only")
        self.assertEqual(result.returncode, 0, result.stdout)
        calls = self.calls()
        for suite in ("test:browser", "test:desktop"):
            self.assertTrue(any(c.startswith("pnpm") and suite in c for c in calls), "%s not run: %s" % (suite, calls))
        unit = [c for c in calls
                if c.startswith(("cargo test", "cargo nextest")) or c.startswith("pnpm --filter desktop test ")]
        self.assertEqual(unit, [])
        self.assertNotIn("tooling + hooks + fixtures", result.stdout)


@unittest.skipUnless(BASH and os.name == "posix", "needs a POSIX system")
class ChangeCheckTest(unittest.TestCase):
    def changed(self, last: str, head: str) -> str:
        workflow = ci.load_workflows()["nightly.yml"]
        script = [s["run"] for job in ci.jobs(workflow).values() for s in ci.steps(job) if s.get("id") == "compare"]
        self.assertEqual(len(script), 1, "nightly.yml needs one step with `id: compare`")
        with tempfile.TemporaryDirectory() as name:
            tmp = Path(name)
            write(tmp / "gh", '#!/bin/sh\nprintf "%s\\n" "$FAKE_LAST"\n', 0o755)
            output = tmp / "output"
            env = clean_env(PATH=str(tmp) + os.pathsep + os.environ["PATH"], FAKE_LAST=last, HEAD_SHA=head,
                            REPO="owner/repo", GH_TOKEN="unused", GITHUB_OUTPUT=str(output))
            # The flags GitHub uses for `shell: bash`.
            result = subprocess.run([str(BASH), "--noprofile", "--norc", "-eo", "pipefail", "-c", script[0]],
                                    env=env, cwd=name, timeout=60, stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, universal_newlines=True)
            self.assertEqual(result.returncode, 0, result.stdout)
            return read(output).strip()

    # T03-AC2
    def test_t03_ac2_the_nightly_is_skipped_when_main_is_at_the_last_nightly_commit(self) -> None:
        self.assertEqual(self.changed(last="aaa111", head="aaa111"), "changed=false")

    # T03-AC2
    def test_t03_ac2_the_nightly_runs_when_main_moved_since_the_last_nightly(self) -> None:
        self.assertEqual(self.changed(last="aaa111", head="bbb222"), "changed=true")

    # T03-AC2
    def test_t03_ac2_the_first_nightly_runs(self) -> None:
        self.assertEqual(self.changed(last="", head="bbb222"), "changed=true")


if __name__ == "__main__":
    unittest.main()
