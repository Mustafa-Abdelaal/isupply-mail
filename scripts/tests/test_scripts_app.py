"""scripts/* wired to the app (docs/wayfinder/v1/tickets/01-bootstrap-workspace.md).

The planted-violation tests work in a copy of the repo under the user cache, never in the real tree.
They take minutes, so they run only when the wiring differs from origin/main, with ISUPPLY_SLOW=1 or with
`-k t01...`. `scripts/test --fast` always skips them, as do the copy itself and machines without cargo and pnpm.
"""

from __future__ import annotations

import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Dict, List, Optional

try:
    import fcntl
except ImportError:  # Windows
    fcntl = None  # type: ignore

REPO = Path(__file__).resolve().parents[2]
BASH = shutil.which("bash")
EXTRA_PATH = [str(Path.home() / ".cargo" / "bin"), str(Path.home() / ".local" / "bin")]
SEARCH_PATH = os.pathsep.join([os.environ.get("PATH", "")] + EXTRA_PATH)
HAVE_TOOLCHAIN = all(shutil.which(t, path=SEARCH_PATH) for t in ("cargo", "node", "pnpm", "git"))


def clean_env(**extra: str) -> Dict[str, str]:
    """The environment without git hook and workboy variables, which would point at the real tree."""
    drop = ("GIT_", "WORKBOY_", "ISUPPLY_")
    env = {k: v for k, v in os.environ.items() if not k.startswith(drop)}
    env["NO_COLOR"] = "1"
    env.update(extra)
    return env


def run(cwd: Path, env: Dict[str, str], *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [str(BASH), *args], cwd=str(cwd), env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        universal_newlines=True, timeout=3600,  # the first build is cold
    )


def write_exe(path: Path, body: str) -> None:
    path.write_text("#!/bin/sh\n" + body)
    path.chmod(0o755)


# The files whose change can break the wiring these slow tests prove.
WIRING = re.compile(
    r"^(scripts/(check|fmt|lint|test|setup|lib/.*|tests/test_scripts_app\.py)|Cargo\.toml|package\.json|"
    r"pnpm-workspace\.yaml|rust-toolchain\.toml|\.nvmrc|eslint\.config\.js|\.prettier(rc\.json|ignore)|"
    r"apps/desktop/(package\.json|tsconfig[^/]*|vite\.config\.ts))$"
)


def wiring_wanted() -> bool:
    """True when asked for (ISUPPLY_SLOW=1 or -k t01...) or when the wiring differs from origin/main."""
    if os.environ.get("ISUPPLY_SLOW") == "1" or any("t01" in arg for arg in sys.argv):
        return True

    def git(*args: str) -> str:
        done = subprocess.run(["git", *args], cwd=str(REPO), env=clean_env(), stdout=subprocess.PIPE,
                              stderr=subprocess.DEVNULL, universal_newlines=True)
        return done.stdout if done.returncode == 0 else ""

    base = git("merge-base", "HEAD", "origin/main").strip() or "HEAD"
    changed = git("diff", "--name-only", base).splitlines() + git("ls-files", "--others", "--exclude-standard").splitlines()
    return any(WIRING.match(name) for name in changed)


@unittest.skipUnless(BASH and HAVE_TOOLCHAIN and fcntl, "needs bash, cargo, node, pnpm and a POSIX system")
@unittest.skipUnless(wiring_wanted(), "slow: the script wiring is unchanged (ISUPPLY_SLOW=1 forces it)")
@unittest.skipIf(os.environ.get("ISUPPLY_FAST") == "1", "slow: skipped by scripts/test --fast")
@unittest.skipIf(os.environ.get("ISUPPLY_NESTED") == "1", "already inside the copied repo")
class PlantedViolationTest(unittest.TestCase):
    """One shared copy of the repo; each test plants one violation and removes it again."""

    @classmethod
    def setUpClass(cls) -> None:
        # A stable location keeps the Rust build warm; the lock serialises parallel runs.
        base = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache") / "isupply-mail" / "ac3"
        base.mkdir(parents=True, exist_ok=True)
        lock = open(str(base / "lock"), "w")
        cls.addClassCleanup(lock.close)
        fcntl.flock(lock, fcntl.LOCK_EX)
        cls.copy = base / "repo"
        shutil.rmtree(cls.copy, ignore_errors=True)
        cls.addClassCleanup(shutil.rmtree, cls.copy, True)
        cls.env = clean_env(ISUPPLY_NESTED="1", CARGO_TARGET_DIR=str(base / "target"))

        listed = subprocess.run(
            ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
            cwd=str(REPO), env=clean_env(), check=True, stdout=subprocess.PIPE,
        ).stdout.decode("utf-8")
        for name in filter(None, listed.split("\0")):
            source = REPO / name
            if not source.is_file():
                continue
            target = cls.copy / name
            target.parent.mkdir(parents=True, exist_ok=True)
            # Fresh mtimes (copy, not copy2) so cargo rebuilds over an earlier run's artifacts.
            shutil.copy(str(source), str(target))
        for args in (["init", "-q", "-b", "main"], ["add", "-A"],
                     ["-c", "user.email=t@t", "-c", "user.name=t", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "copy"]):
            subprocess.run(["git", *args], cwd=str(cls.copy), env=cls.env, check=True, stdout=subprocess.DEVNULL)

        cls.setup_result = run(cls.copy, cls.env, "scripts/setup", "--quiet")
        cls.clean_result = run(cls.copy, cls.env, "scripts/check")

    def plant(self, name: str, text: str) -> None:
        path = self.copy / name
        before: Optional[str] = path.read_text(encoding="utf-8") if path.exists() else None

        def restore() -> None:
            if before is None:
                path.unlink()
            else:
                path.write_text(before, encoding="utf-8")

        path.write_text((before or "") + text, encoding="utf-8")
        self.addCleanup(restore)

    def assert_step_fails(self, step: str, *command: str) -> None:
        result = run(self.copy, self.env, *command)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("[fail] " + step, result.stdout)

    # T01-AC7
    def test_t01_ac7_check_is_green_on_a_fresh_copy_after_setup(self) -> None:
        self.assertEqual(self.setup_result.returncode, 0, self.setup_result.stdout)
        self.assertEqual(self.clean_result.returncode, 0, self.clean_result.stdout[-6000:])

    # T01-AC3
    def test_t01_ac3_fmt_check_fails_on_unformatted_rust(self) -> None:
        self.plant("crates/mail-core/src/lib.rs", "\npub fn zz_planted_fmt( ) {}\n")
        self.assert_step_fails("cargo fmt", "scripts/fmt", "--check")

    # T01-AC3
    def test_t01_ac3_fmt_check_fails_on_unformatted_typescript(self) -> None:
        self.plant("apps/desktop/src/zzPlanted.ts", "export const  zzPlanted={a:1}\n")
        self.assert_step_fails("prettier", "scripts/fmt", "--check")

    # T01-AC3
    def test_t01_ac3_lint_fails_on_a_clippy_warning(self) -> None:
        self.plant("crates/mail-core/src/lib.rs", "\npub fn zz_planted_clippy(v: &Vec<u8>) -> bool {\n    v.len() == 0\n}\n")
        self.assert_step_fails("clippy", "scripts/lint")

    # T01-AC3
    def test_t01_ac3_lint_fails_on_an_eslint_error(self) -> None:
        self.plant("apps/desktop/src/zzPlanted.ts", "export const zzPlanted = (value: any) => value;\n")
        self.assert_step_fails("eslint", "scripts/lint")

    # T01-AC3
    def test_t01_ac3_lint_fails_on_a_type_error(self) -> None:
        self.plant("apps/desktop/src/zzPlanted.ts", "export const zzPlanted: number = 'text';\n")
        self.assert_step_fails("tsc", "scripts/lint")

    # T01-AC3
    def test_t01_ac3_test_fails_on_a_failing_rust_test(self) -> None:
        self.plant(
            "crates/mail-core/src/lib.rs",
            "\n#[cfg(test)]\nmod zz_planted {\n    #[test]\n    fn zz_planted_fails() {\n        assert_eq!(1, 2);\n    }\n}\n",
        )
        self.assert_step_fails("cargo test", "scripts/test", "-k", "zz_planted")

    # T01-AC3
    def test_t01_ac3_test_fails_on_a_failing_vitest_test(self) -> None:
        self.plant(
            "apps/desktop/src/zzPlanted.test.ts",
            "import { expect, it } from 'vitest';\n\nit('zz_planted fails', () => expect(1).toBe(2));\n",
        )
        self.assert_step_fails("vitest", "scripts/test", "-k", "zz_planted")

    # T01-AC3
    def test_t01_ac3_a_filter_that_matches_nothing_passes(self) -> None:
        result = run(self.copy, self.env, "scripts/test", "-k", "zz_matches_nothing")
        self.assertEqual(result.returncode, 0, result.stdout)


class MarkerTest(unittest.TestCase):
    # T01-AC4
    def test_t01_ac4_no_placeholder_marker_is_left(self) -> None:
        marker = "STACK" + ":"
        files: List[Path] = [REPO / n for n in ("AGENTS.md", "CLAUDE.md", "README.md", "CONTRIBUTING.md")]
        for top in ("scripts", ".claude/hooks", ".claude/rules", "docs"):
            files += [p for p in (REPO / top).rglob("*") if p.is_file() and "__pycache__" not in p.parts]
        history = (REPO / "docs" / "decisions", REPO / "docs" / "wayfinder")  # they describe the convention
        found = [
            p.relative_to(REPO).as_posix() for p in files
            if not any(h in p.parents for h in history) and marker in p.read_text(encoding="utf-8", errors="replace")
        ]
        self.assertEqual(found, [])

    # T01-AC4
    @unittest.skipUnless(BASH, "bash not available")
    def test_t01_ac4_stack_ready_follows_the_workspace_cargo_toml(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            lib = Path(tmp) / "scripts" / "lib"
            lib.mkdir(parents=True)
            shutil.copy(str(REPO / "scripts" / "lib" / "common.sh"), str(lib))
            probe = ". scripts/lib/common.sh; stack_ready"
            self.assertNotEqual(run(Path(tmp), clean_env(), "-c", probe).returncode, 0)
            (Path(tmp) / "Cargo.toml").write_text("[workspace]\n")
            self.assertEqual(run(Path(tmp), clean_env(), "-c", probe).returncode, 0)


@unittest.skipUnless(BASH and os.name == "posix", "needs a POSIX system")
class ToolchainTest(unittest.TestCase):
    def setUp(self) -> None:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.bin = self.tmp / "bin"
        self.bin.mkdir()

    def restricted_env(self, *tools: str) -> Dict[str, str]:
        """PATH holds only the named tools and HOME is empty, so nothing else can be found."""
        for tool in tools:
            found = shutil.which(tool)
            if found:
                (self.bin / tool).symlink_to(found)
        return clean_env(PATH=str(self.bin), HOME=str(self.tmp))

    # T01-AC5
    def test_t01_ac5_doctor_names_each_missing_tool_with_its_install_command(self) -> None:
        env = self.restricted_env("bash", "dirname", "sed", "tr", "uname", "grep", "git")
        result = run(REPO, env, "scripts/doctor")
        self.assertEqual(result.returncode, 1, result.stdout)
        channel = re.search(r'channel = "([^"]+)"', (REPO / "rust-toolchain.toml").read_text()).group(1)  # type: ignore
        expected = [
            "rustup (required)", "sudo apt install rustup",
            "rustup toolchain install " + channel,
            "node " + (REPO / ".nvmrc").read_text().strip(), "nvm install",
            "pnpm (required)", "npm install -g pnpm@10 --prefix ~/.local",
            "docker", "sudo apt install docker.io",
        ]
        if platform.system() == "Linux":
            expected += ["Tauri Linux libraries", "sudo apt install libwebkit2gtk-4.1-dev"]
        for text in expected:
            self.assertIn(text, result.stdout)
        self.assertNotRegex(result.stdout, r"curl [^\n]*\| *(ba)?sh")

    # T01-AC2
    def test_t01_ac2_dev_desktop_runs_tauri_dev(self) -> None:
        repo = self.tmp / "repo"
        (repo / "scripts" / "lib").mkdir(parents=True)
        shutil.copy(str(REPO / "scripts" / "dev"), str(repo / "scripts"))
        shutil.copy(str(REPO / "scripts" / "lib" / "common.sh"), str(repo / "scripts" / "lib"))
        (repo / "Cargo.toml").write_text("[workspace]\n")
        env = self.restricted_env("bash", "dirname")
        log = self.tmp / "pnpm.log"
        write_exe(self.bin / "pnpm", 'echo "$*" >>"%s"\n' % log)
        for name in ("node", "cargo"):
            write_exe(self.bin / name, "exit 0\n")
        result = run(repo, env, "scripts/dev", "desktop")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(
            log.read_text().splitlines(),
            ["install --frozen-lockfile --prefer-offline", "--filter desktop tauri dev"],
        )


class WorkboyConfigTest(unittest.TestCase):
    # T01-AC6
    def test_t01_ac6_workboy_toml_names_profile_pipeline_tools_target_and_trailers(self) -> None:
        text = (REPO / ".workboy.toml").read_text(encoding="utf-8")
        self.assertRegex(text, r'(?m)^profile = "scripts"')
        pipeline = re.search(r'(?m)^pipeline = "([^"]+)"', text)
        self.assertIsNotNone(pipeline)
        self.assertTrue((REPO / pipeline.group(1)).is_file())  # type: ignore
        for tool in ("check", "test", "lint", "fmt"):
            self.assertRegex(text, r'(?m)^%s = "scripts/%s"' % (tool, tool))
        self.assertRegex(text, r'(?m)^CARGO_TARGET_DIR = "[^"]+"')
        self.assertRegex(text, r'(?m)^commit_trailers = \[".+"\]')


if __name__ == "__main__":
    unittest.main()
