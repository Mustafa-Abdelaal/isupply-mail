"""The test harness (docs/wayfinder/v1/tickets/02-test-harness.md).

Script wiring is checked in a throwaway repo with fake cargo and pnpm, which only log how they were called.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any, Dict, List

REPO = Path(__file__).resolve().parents[2]
APP = REPO / "apps" / "desktop"
BASH = shutil.which("bash")
TRACE = REPO / "scripts" / "agent" / "trace_acs.py"


def clean_env(**extra: str) -> Dict[str, str]:
    env = {k: v for k, v in os.environ.items() if not k.startswith(("GIT_", "WORKBOY_", "ISUPPLY_"))}
    env.update(NO_COLOR="1", PYTHONDONTWRITEBYTECODE="1")
    env.update(extra)
    return env


def write(path: Path, text: str, mode: int = 0o644) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    path.chmod(mode)


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8") if path.is_file() else ""


@unittest.skipUnless(BASH and os.name == "posix", "needs a POSIX system")
class FakeRepoCase(unittest.TestCase):
    def setUp(self) -> None:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.repo = self.tmp / "repo"
        self.bin = self.tmp / "bin"
        self.bin.mkdir()
        self.log = self.tmp / "calls.log"
        write(self.repo / "Cargo.toml", "[workspace]\n")
        write(self.repo / "scripts" / "tests" / "test_nothing.py",
              "import unittest\n\n\nclass T(unittest.TestCase):\n    def test_integration_nothing(self):\n        pass\n")
        shutil.copy(str(REPO / "scripts" / "lib" / "common.sh"), str(self.mkdir("scripts/lib")))
        for tool in ("bash", "sh", "dirname", "basename", "sed", "grep", "sort", "tr", "uname", "git", "mkdir",
                     "rm", "cp", "mv", "cat", "date", "touch", "env"):
            found = shutil.which(tool)
            if found:
                (self.bin / tool).symlink_to(found)
        for name in ("cargo", "cargo-mutants", "pnpm", "node"):
            write(self.bin / name,
                  '#!/bin/sh\necho "%s $* [integration=${ISUPPLY_INTEGRATION:-}]" >>"%s"\n' % (name, self.log), 0o755)

    def mkdir(self, name: str) -> Path:
        path = self.repo / name
        path.mkdir(parents=True, exist_ok=True)
        return path

    def script(self, name: str, *args: str) -> subprocess.CompletedProcess:
        source = REPO / "scripts" / name
        self.assertTrue(source.is_file(), "scripts/%s does not exist" % name)
        shutil.copy(str(source), str(self.mkdir("scripts")))
        env = clean_env(PATH=str(self.bin), HOME=str(self.tmp), PYTHON=sys.executable, DISPLAY=":0")
        return subprocess.run([str(BASH), "scripts/" + name, *args], cwd=str(self.repo), env=env, timeout=300,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True)

    def calls(self) -> List[str]:
        lines = read(self.log).splitlines()
        if self.log.exists():
            self.log.unlink()
        return lines


class IntegrationTierTest(FakeRepoCase):
    # T02-AC2
    def test_t02_ac2_rust_integration_tests_run_only_with_the_integration_flag(self) -> None:
        result = self.script("test")
        self.assertEqual(result.returncode, 0, result.stdout)
        plain = self.calls()
        self.assertTrue(any(c.startswith("cargo test") for c in plain), plain)
        self.assertEqual([c for c in plain if "ignored" in c or "[integration=1]" in c], [])

        for flag in ("--integration", "--integration-only"):
            result = self.script("test", flag)
            self.assertEqual(result.returncode, 0, result.stdout)
            calls = self.calls()
            self.assertTrue(
                any(c.startswith("cargo") and "ignored" in c and "[integration=1]" in c for c in calls),
                "%s does not run the ignored Rust tests: %s" % (flag, calls),
            )


class E2eTest(FakeRepoCase):
    # T02-AC5
    def test_t02_ac5_scripts_test_e2e_runs_the_browser_and_desktop_suites(self) -> None:
        result = self.script("test")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual([c for c in self.calls() if "test:browser" in c or "test:desktop" in c], [])

        result = self.script("test", "--e2e")
        self.assertEqual(result.returncode, 0, result.stdout)
        calls = self.calls()
        for suite in ("test:browser", "test:desktop"):
            self.assertTrue(any(c.startswith("pnpm") and suite in c for c in calls), "%s not run: %s" % (suite, calls))


class AppConfigTest(unittest.TestCase):
    def package(self) -> Dict[str, Any]:
        return json.loads(read(APP / "package.json"))

    # T02-AC3
    def test_t02_ac3_the_app_uses_vitest_testing_library_and_the_tauri_api(self) -> None:
        package = self.package()
        everything = dict(package.get("dependencies", {}), **package.get("devDependencies", {}))
        for name in ("vitest", "@testing-library/react", "@tauri-apps/api"):
            self.assertIn(name, everything)

    # T02-AC4
    def test_t02_ac4_playwright_is_wired_with_a_config(self) -> None:
        package = self.package()
        self.assertIn("@playwright/test", package.get("devDependencies", {}))
        self.assertIn("playwright", package["scripts"].get("test:browser", ""))
        self.assertTrue((APP / "playwright.config.ts").is_file())

    # T02-AC5
    def test_t02_ac5_wdio_uses_the_tauri_service_with_the_embedded_provider(self) -> None:
        package = self.package()
        self.assertIn("@wdio/tauri-service", package.get("devDependencies", {}))
        self.assertIn("wdio", package["scripts"].get("test:desktop", ""))
        config = read(APP / "wdio.conf.ts")
        self.assertIn("tauri", config)
        self.assertRegex(config, r"""driverProvider\s*:\s*['"]embedded['"]""")


class WebDriverFeatureTest(unittest.TestCase):
    def crates(self, *extra: str) -> List[str]:
        cargo = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
        if not Path(cargo).exists():
            self.skipTest("cargo is not installed")
        result = subprocess.run(
            [cargo, "tree", "-p", "isupply-mail-desktop", "-e", "normal", "--target", "all", "--prefix", "none", *extra],
            cwd=str(REPO), env=clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        return sorted({line.split()[0] for line in result.stdout.splitlines() if line.strip()})

    # T02-AC5
    def test_t02_ac5_the_release_build_lacks_the_webdriver_plugin(self) -> None:
        with_feature = self.crates("--features", "e2e")
        self.assertTrue([c for c in with_feature if c.startswith("tauri-plugin") and "webdriver" in c], with_feature)
        # A release build uses the default features.
        self.assertEqual([c for c in self.crates() if "webdriver" in c or "wdio" in c], [])


TICKET = "---\nstatus: %s\n---\n# T\n\n## Acceptance criteria\n\n%s\n"


class TraceTest(unittest.TestCase):
    def setUp(self) -> None:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name)

    def ticket(self, number: str, status: str, *criteria: int) -> None:
        lines = "\n".join("- T%s-AC%d: something." % (number, n) for n in criteria)
        write(self.repo / "docs" / "wayfinder" / "v1" / "tickets" / (number + "-x.md"), TICKET % (status, lines))

    def mention(self, name: str, *ids: str) -> None:
        marker = "#" if name.endswith(".py") else "//"
        write(self.repo / name, "".join("%s %s\n" % (marker, i) for i in ids))

    def trace(self) -> subprocess.CompletedProcess:
        self.assertTrue(TRACE.is_file(), "scripts/agent/trace_acs.py does not exist")
        target = self.repo / "scripts" / "agent" / "trace_acs.py"
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(str(TRACE), str(target))
        return subprocess.run([sys.executable, str(target)], cwd=str(self.repo), env=clean_env(), timeout=120,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True)

    # T02-AC6
    def test_t02_ac6_lists_each_criterion_of_closed_tickets_with_its_tests(self) -> None:
        self.ticket("90", "closed", 1, 2, 3)
        self.mention("crates/mail-core/tests/zz_rust.rs", "T90-AC1")
        self.mention("apps/desktop/src/zz_ui.test.tsx", "T90-AC2")
        self.mention("scripts/tests/test_zz.py", "T90-AC3")
        result = self.trace()
        self.assertEqual(result.returncode, 0, result.stdout)
        for text in ("T90-AC1", "T90-AC2", "T90-AC3", "zz_rust.rs", "zz_ui.test.tsx", "test_zz.py"):
            self.assertIn(text, result.stdout)

    # T02-AC6
    def test_t02_ac6_fails_when_a_closed_criterion_has_no_test(self) -> None:
        self.ticket("90", "closed", 1, 2)
        self.mention("scripts/tests/test_zz.py", "T90-AC1")
        # A mention outside a test is not a test.
        self.mention("crates/mail-core/src/lib.rs", "T90-AC2")
        self.mention("docs/notes.md", "T90-AC2")
        result = self.trace()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("T90-AC2", result.stdout)

    # T02-AC6
    def test_t02_ac6_a_longer_id_does_not_cover_a_shorter_one(self) -> None:
        self.ticket("90", "closed", 1)
        self.mention("scripts/tests/test_zz.py", "T90-AC10")
        result = self.trace()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("T90-AC1", result.stdout)

    # T02-AC6
    def test_t02_ac6_open_tickets_need_no_tests_yet(self) -> None:
        self.ticket("90", "closed", 1)
        self.ticket("91", "open", 1)
        self.mention("scripts/tests/test_zz.py", "T90-AC1")
        result = self.trace()
        self.assertEqual(result.returncode, 0, result.stdout)

    # T02-AC6
    def test_t02_ac6_this_repository_passes(self) -> None:
        self.assertTrue(TRACE.is_file(), "scripts/agent/trace_acs.py does not exist")
        result = subprocess.run([sys.executable, str(TRACE)], cwd=str(REPO), env=clean_env(), timeout=120,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("T01-AC1", result.stdout)


class CheckRunsTraceTest(FakeRepoCase):
    # T02-AC6
    def test_t02_ac6_scripts_check_fails_when_traceability_fails(self) -> None:
        for name in ("fmt", "lint", "test"):
            write(self.repo / "scripts" / name, "#!/bin/sh\nexit 0\n", 0o755)
        trace = self.repo / "scripts" / "agent" / "trace_acs.py"
        for code in (0, 1):
            write(trace, "import sys\nprint('trace ran', flush=True)\nsys.exit(%d)\n" % code, 0o755)
            result = self.script("check")
            self.assertIn("trace ran", result.stdout)
            self.assertEqual(result.returncode, code, result.stdout)


class MutantsTest(FakeRepoCase):
    def mutants(self, *args: str) -> List[str]:
        result = self.script("mutants", *args)
        self.assertEqual(result.returncode, 0, result.stdout)
        return self.calls()

    @staticmethod
    def cargo_runs(calls: List[str]) -> List[str]:
        return [c for c in calls if c.startswith("cargo") and "mutants" in c and "target/mutants" in c]

    @staticmethod
    def stryker_runs(calls: List[str]) -> List[str]:
        return [c for c in calls if c.startswith("pnpm") and "stryker" in c]

    # T02-AC7
    def test_t02_ac7_crate_runs_cargo_mutants_only(self) -> None:
        calls = self.mutants("crate")
        self.assertTrue(self.cargo_runs(calls), calls)
        self.assertEqual(self.stryker_runs(calls), [])

    # T02-AC7
    def test_t02_ac7_ui_runs_stryker_only(self) -> None:
        calls = self.mutants("ui")
        self.assertTrue(self.stryker_runs(calls), calls)
        self.assertEqual([c for c in calls if c.startswith("cargo") and "mutants" in c], [])

    # T02-AC7
    def test_t02_ac7_no_argument_runs_both(self) -> None:
        calls = self.mutants()
        self.assertTrue(self.cargo_runs(calls), calls)
        self.assertTrue(self.stryker_runs(calls), calls)

    # T02-AC7
    def test_t02_ac7_an_unknown_target_fails(self) -> None:
        result = self.script("mutants", "nonsense")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertEqual(self.calls(), [])

    # T02-AC7
    def test_t02_ac7_stryker_reports_under_target_mutants_and_check_stays_fast(self) -> None:
        configs = [p for p in list(APP.glob("stryker*")) + list(APP.glob(".stryker*")) if p.is_file()]
        self.assertTrue(configs, "no Stryker config in apps/desktop")
        self.assertIn("target/mutants", "".join(read(p) for p in configs))
        for name in ("check", "test", "lint", "fmt"):
            code = [ln for ln in read(REPO / "scripts" / name).splitlines() if not ln.lstrip().startswith("#")]
            self.assertNotRegex("\n".join(code), r"scripts/mutants|stryker|cargo[ -]mutants")


class StrategyDocTest(unittest.TestCase):
    # T02-AC8
    def test_t02_ac8_strategy_names_the_real_tools_and_commands(self) -> None:
        text = read(REPO / "docs" / "testing" / "strategy.md")
        for name in ("Vitest", "Testing Library", "Playwright", "WebdriverIO", "cargo-mutants", "Stryker",
                     "scripts/test --integration", "scripts/test --e2e", "scripts/mutants", "trace_acs.py",
                     "target/mutants", "crates/mail-core/tests"):
            self.assertIn(name, text)
        self.assertIsNone(re.search(r"arrives?\s+with\s+roadmap\s+ticket\s+02", text))


if __name__ == "__main__":
    unittest.main()
