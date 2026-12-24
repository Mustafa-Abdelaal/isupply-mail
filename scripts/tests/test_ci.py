"""GitHub CI runs the quality gate on Linux, Windows and macOS (docs/wayfinder/v1/tickets/03-ci.md).

These tests read `.github/workflows/*.yml` and `.github/dependabot.yml` the way GitHub would, and
check the behaviour the ticket asks for: which jobs run on which events and platforms, which scripts
they call, caching, path filters, concurrency and Dependabot coverage.

The tooling is standard-library only, so this file carries a small YAML reader. It covers the block
style used by GitHub workflow files (mappings, sequences, `- key: value` items, single-line flow
`[...]`/`{...}`, quoted scalars, `|`/`>` block scalars and comments). Keep workflow files inside that
subset: no anchors, aliases, tags or multi-document streams.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import unittest
from pathlib import Path
from typing import Any, Dict, Iterable, List, Tuple

REPO = Path(__file__).resolve().parents[2]
WORKFLOWS_DIR = REPO / ".github" / "workflows"
DEPENDABOT = REPO / ".github" / "dependabot.yml"
AGENTIC_README = REPO / "docs" / "agentic" / "README.md"


# --------------------------------------------------------------------------------------------
# A minimal YAML reader for GitHub workflow files.
# --------------------------------------------------------------------------------------------


class YamlSubsetError(ValueError):
    pass


def _strip_comment(line: str) -> str:
    in_single = in_double = False
    for i, ch in enumerate(line):
        if ch == "'" and not in_double:
            in_single = not in_single
        elif ch == '"' and not in_single:
            in_double = not in_double
        elif ch == "#" and not in_single and not in_double and (i == 0 or line[i - 1] in " \t"):
            return line[:i].rstrip()
    return line.rstrip()


def _indent(line: str) -> int:
    return len(line) - len(line.lstrip(" "))


def _split_flow(body: str) -> List[str]:
    parts: List[str] = []
    depth = 0
    cur = ""
    quote = ""
    for ch in body:
        if quote:
            cur += ch
            if ch == quote:
                quote = ""
            continue
        if ch in "'\"":
            quote = ch
        elif ch in "[{":
            depth += 1
        elif ch in "]}":
            depth -= 1
        elif ch == "," and depth == 0:
            parts.append(cur.strip())
            cur = ""
            continue
        cur += ch
    if cur.strip():
        parts.append(cur.strip())
    return parts


_KEY_RE = re.compile(r"""^("(?:[^"\\]|\\.)*"|'(?:[^']|'')*'|[^\s"'\[\]{}#&*!|>%@`-][^:]*?|-[^\s:][^:]*?)\s*:(?:\s+(.*)|)$""")


def _scalar(text: str) -> Any:
    text = text.strip()
    if text == "":
        return None
    if text.startswith("[") and text.endswith("]"):
        return [_scalar(p) for p in _split_flow(text[1:-1])]
    if text.startswith("{") and text.endswith("}"):
        out: Dict[str, Any] = {}
        for p in _split_flow(text[1:-1]):
            m = _KEY_RE.match(p)
            if not m:
                raise YamlSubsetError(f"bad flow mapping entry {p!r}")
            out[_key(m.group(1))] = _scalar(m.group(2) or "")
        return out
    if text.startswith('"') and text.endswith('"') and len(text) >= 2:
        return bytes(text[1:-1], "utf-8").decode("unicode_escape")
    if text.startswith("'") and text.endswith("'") and len(text) >= 2:
        return text[1:-1].replace("''", "'")
    low = text.lower()
    if low in ("true", "false"):
        return low == "true"
    if low in ("null", "~"):
        return None
    if re.fullmatch(r"-?\d+", text):
        return int(text)
    return text


def _key(text: str) -> str:
    value = _scalar(text)
    return str(value).lower() if isinstance(value, bool) else str(value)


class _Reader:
    def __init__(self, text: str) -> None:
        raw = text.replace("\r\n", "\n").split("\n")
        self.raw = raw
        self.lines = [_strip_comment(line) for line in raw]

    def _next(self, i: int) -> int:
        while i < len(self.lines) and (self.lines[i].strip() == "" or self.lines[i].strip() == "---"):
            i += 1
        return i

    def parse(self) -> Any:
        i = self._next(0)
        if i >= len(self.lines):
            return None
        value, i = self._block(i, _indent(self.lines[i]))
        i = self._next(i)
        if i < len(self.lines):
            raise YamlSubsetError(f"unexpected content at line {i + 1}: {self.raw[i]!r}")
        return value

    def _block(self, i: int, indent: int) -> Tuple[Any, int]:
        line = self.lines[i]
        if line.lstrip().startswith("- ") or line.strip() == "-":
            return self._seq(i, indent)
        return self._map(i, indent)

    def _block_scalar(self, i: int, parent_indent: int, header: str) -> Tuple[str, int]:
        body: List[str] = []
        j = i
        while j < len(self.raw) and (self.raw[j].strip() == "" or _indent(self.raw[j]) > parent_indent):
            body.append(self.raw[j])
            j += 1
        while body and body[-1].strip() == "":
            body.pop()
            j -= 1
        nonblank = [b for b in body if b.strip()]
        cut = min((_indent(b) for b in nonblank), default=0)
        lines = [b[cut:] if b.strip() else "" for b in body]
        if header.startswith(">"):
            text = " ".join(lines)
        else:
            text = "\n".join(lines)
        if "-" not in header:
            text += "\n"
        return text, j

    def _value_after_key(self, i: int, indent: int, rest: str) -> Tuple[Any, int]:
        rest = rest.strip()
        if rest.startswith("|") or rest.startswith(">"):
            return self._block_scalar(i + 1, indent, rest)
        if rest:
            if rest[0] in "[{":
                # Flow collections may continue over several lines.
                while rest.count("[") + rest.count("{") > rest.count("]") + rest.count("}"):
                    i += 1
                    if i >= len(self.lines):
                        raise YamlSubsetError("unterminated flow collection")
                    rest += " " + self.lines[i].strip()
                return _scalar(rest), i + 1
            # Plain scalars may fold onto more-indented continuation lines.
            j = i + 1
            while j < len(self.lines) and self.lines[j].strip() and _indent(self.lines[j]) > indent:
                if _KEY_RE.match(self.lines[j].strip()) or self.lines[j].lstrip().startswith("- "):
                    break
                rest += " " + self.lines[j].strip()
                j += 1
            return _scalar(rest), j
        j = self._next(i + 1)
        if j < len(self.lines):
            child = _indent(self.lines[j])
            is_seq = self.lines[j].lstrip().startswith("-")
            if child > indent or (child == indent and is_seq):
                return self._block(j, child)
        return None, i + 1

    def _map(self, i: int, indent: int) -> Tuple[Dict[str, Any], int]:
        out: Dict[str, Any] = {}
        while True:
            i = self._next(i)
            if i >= len(self.lines):
                return out, i
            line = self.lines[i]
            ind = _indent(line)
            if ind < indent:
                return out, i
            if ind > indent:
                raise YamlSubsetError(f"bad indentation at line {i + 1}: {self.raw[i]!r}")
            stripped = line.strip()
            if stripped.startswith("- "):
                return out, i
            m = _KEY_RE.match(stripped)
            if not m:
                raise YamlSubsetError(f"expected 'key: value' at line {i + 1}: {self.raw[i]!r}")
            value, i = self._value_after_key(i, indent, m.group(2) or "")
            out[_key(m.group(1))] = value

    def _seq(self, i: int, indent: int) -> Tuple[List[Any], int]:
        out: List[Any] = []
        while True:
            i = self._next(i)
            if i >= len(self.lines):
                return out, i
            line = self.lines[i]
            ind = _indent(line)
            stripped = line.strip()
            if ind != indent or not (stripped.startswith("- ") or stripped == "-"):
                if ind > indent:
                    raise YamlSubsetError(f"bad indentation at line {i + 1}: {self.raw[i]!r}")
                return out, i
            content = stripped[1:].lstrip()
            if content == "":
                j = self._next(i + 1)
                if j < len(self.lines) and _indent(self.lines[j]) > indent:
                    value, i = self._block(j, _indent(self.lines[j]))
                else:
                    value, i = None, i + 1
                out.append(value)
                continue
            item_indent = indent + (len(stripped) - len(content))
            if _KEY_RE.match(content) or content.startswith("- "):
                # Re-read the item as a block that starts at the item's content column.
                self.lines[i] = " " * item_indent + content
                self.raw[i] = " " * item_indent + self.raw[i].lstrip()[1:].lstrip()
                value, i = self._block(i, item_indent)
            else:
                value, i = self._value_after_key(i, item_indent - 1, content)
            out.append(value)


def load_yaml(path: Path) -> Any:
    return _Reader(path.read_text(encoding="utf-8")).parse()


# --------------------------------------------------------------------------------------------
# Workflow helpers.
# --------------------------------------------------------------------------------------------


def load_workflows() -> Dict[str, Dict[str, Any]]:
    out: Dict[str, Dict[str, Any]] = {}
    if not WORKFLOWS_DIR.is_dir():
        return out
    for path in sorted(list(WORKFLOWS_DIR.glob("*.yml")) + list(WORKFLOWS_DIR.glob("*.yaml"))):
        data = load_yaml(path)
        out[path.name] = data if isinstance(data, dict) else {}
    return out


def triggers(wf: Dict[str, Any]) -> Dict[str, Any]:
    on = wf.get("on", wf.get("true"))
    if isinstance(on, str):
        return {on: None}
    if isinstance(on, list):
        return {str(t): None for t in on}
    if isinstance(on, dict):
        return on
    return {}


def runs_on_push_to_main(wf: Dict[str, Any]) -> bool:
    trig = triggers(wf)
    if "push" not in trig:
        return False
    push = trig["push"] or {}
    branches = push.get("branches") if isinstance(push, dict) else None
    if branches is None:
        return True
    if isinstance(branches, str):
        branches = [branches]
    return "main" in branches or "*" in branches or "**" in branches


def jobs(wf: Dict[str, Any]) -> Dict[str, Dict[str, Any]]:
    j = wf.get("jobs") or {}
    return {k: (v or {}) for k, v in j.items()} if isinstance(j, dict) else {}


def job_runners(job: Dict[str, Any]) -> List[str]:
    """The runner labels a job can land on, with `${{ matrix.x }}` expanded."""
    runs_on = job.get("runs-on")
    labels: List[str] = []
    for item in runs_on if isinstance(runs_on, list) else [runs_on]:
        if not isinstance(item, str):
            continue
        m = re.search(r"\$\{\{\s*matrix\.([\w-]+)\s*\}\}", item)
        if not m:
            labels.append(item.lower())
            continue
        matrix = ((job.get("strategy") or {}).get("matrix")) or {}
        values: List[Any] = []
        axis = matrix.get(m.group(1)) if isinstance(matrix, dict) else None
        if isinstance(axis, list):
            values.extend(axis)
        for inc in (matrix.get("include") or []) if isinstance(matrix, dict) else []:
            if isinstance(inc, dict) and m.group(1) in inc:
                values.append(inc[m.group(1)])
        for v in values:
            labels.append(item.replace(m.group(0), str(v)).lower())
    return labels


def _is_windows(label: str) -> bool:
    return "windows" in label


def _is_macos(label: str) -> bool:
    return "macos" in label


def _is_linux(label: str) -> bool:
    return "ubuntu" in label or "linux" in label


def steps(job: Dict[str, Any]) -> List[Dict[str, Any]]:
    return [s for s in (job.get("steps") or []) if isinstance(s, dict)]


def run_text(job: Dict[str, Any]) -> str:
    return "\n".join(str(s.get("run")) for s in steps(job) if s.get("run"))


def _dump(value: Any) -> str:
    if isinstance(value, dict):
        return " ".join(f"{k} {_dump(v)}" for k, v in value.items())
    if isinstance(value, list):
        return " ".join(_dump(v) for v in value)
    return str(value)


def all_jobs() -> Iterable[Tuple[str, Dict[str, Any], str, Dict[str, Any]]]:
    for fname, wf in load_workflows().items():
        for jname, job in jobs(wf).items():
            yield fname, wf, jname, job


FULL_GATE = re.compile(r"(^|[\s;&|(])scripts/check\b[^\n]*--full\b")
E2E = re.compile(r"(^|[\s;&|(])scripts/(test|check)\b[^\n]*--e2e")
UNIT = re.compile(r"(^|[\s;&|(])scripts/test\b(?![^\n]*--integration-only)")


def linux_gate_jobs() -> List[Tuple[str, Dict[str, Any], str, Dict[str, Any]]]:
    """Linux jobs, in a workflow that runs on pushes to main, that run `scripts/check --full`."""
    return [
        (f, wf, n, j)
        for f, wf, n, j in all_jobs()
        if runs_on_push_to_main(wf)
        and any(_is_linux(r) for r in job_runners(j))
        and FULL_GATE.search(run_text(j))
    ]


def platform_jobs(pred) -> List[Tuple[str, Dict[str, Any], str, Dict[str, Any]]]:
    return [(f, wf, n, j) for f, wf, n, j in all_jobs() if any(pred(r) for r in job_runners(j))]


def _glob_to_re(pattern: str) -> "re.Pattern[str]":
    out = ""
    i = 0
    while i < len(pattern):
        if pattern.startswith("**", i):
            out += ".*"
            i += 2
            if i < len(pattern) and pattern[i] == "/":
                out = out[:-2] + "(?:.*/)?"
                i += 1
            continue
        ch = pattern[i]
        if ch == "*":
            out += "[^/]*"
        elif ch == "?":
            out += "[^/]"
        else:
            out += re.escape(ch)
        i += 1
    return re.compile(out + r"\Z")


def push_triggers_for(wf: Dict[str, Any], changed: List[str]) -> bool:
    """Whether a push to main that changes `changed` starts this workflow (GitHub path filter rules)."""
    if not runs_on_push_to_main(wf):
        return False
    push = triggers(wf).get("push") or {}
    if not isinstance(push, dict):
        return True
    ignore = push.get("paths-ignore")
    paths = push.get("paths")
    if ignore:
        pats = [_glob_to_re(p) for p in ([ignore] if isinstance(ignore, str) else ignore)]
        return not all(any(p.match(f) for p in pats) for f in changed)
    if paths:
        entries = [paths] if isinstance(paths, str) else paths

        def included(f: str) -> bool:
            result = False
            for e in entries:
                neg = e.startswith("!")
                if _glob_to_re(e[1:] if neg else e).match(f):
                    result = not neg
            return result

        return any(included(f) for f in changed)
    return True


# --------------------------------------------------------------------------------------------
# The tests.
# --------------------------------------------------------------------------------------------


class YamlReaderSelfTest(unittest.TestCase):
    def test_reader_handles_workflow_shapes(self) -> None:
        text = (
            "name: CI\n"
            "on:\n"
            "  push:\n"
            "    branches: [main]\n"
            "    paths-ignore:\n"
            "      - 'docs/**'\n"
            "jobs:\n"
            "  a:\n"
            "    runs-on: ${{ matrix.os }}  # comment\n"
            "    strategy:\n"
            "      matrix:\n"
            "        os: [windows-latest, macos-latest]\n"
            "    steps:\n"
            "      - uses: actions/checkout@v6\n"
            "        with:\n"
            "          fetch-depth: 0\n"
            "      - name: Gate\n"
            "        run: |\n"
            "          scripts/check --full\n"
            "          echo '# not a comment'\n"
        )
        data = _Reader(text).parse()
        self.assertEqual(data["on"]["push"]["branches"], ["main"])
        self.assertEqual(data["on"]["push"]["paths-ignore"], ["docs/**"])
        job = data["jobs"]["a"]
        self.assertEqual(job_runners(job), ["windows-latest", "macos-latest"])
        self.assertEqual(job["steps"][0]["with"]["fetch-depth"], 0)
        self.assertEqual(job["steps"][1]["run"], "scripts/check --full\necho '# not a comment'\n")

    def test_every_workflow_and_dependabot_file_parses(self) -> None:
        for path in list(WORKFLOWS_DIR.glob("*.y*ml")) + [DEPENDABOT]:
            with self.subTest(path=path.name):
                self.assertIsInstance(load_yaml(path), dict)


class LinuxJobTest(unittest.TestCase):
    # T03-AC1
    def test_t03_ac1_linux_job_runs_the_full_gate_with_greenmail_on_every_push_to_main(self) -> None:
        found = linux_gate_jobs()
        self.assertTrue(
            found,
            "no Linux job in a workflow triggered by pushes to main runs `scripts/check --full` "
            "(format, lint, unit tests, traceability and GreenMail integration tests)",
        )

    # T03-AC1
    def test_t03_ac1_linux_job_runs_the_desktop_e2e_smoke_test_under_a_virtual_display(self) -> None:
        found = linux_gate_jobs()
        self.assertTrue(found, "no Linux `scripts/check --full` job on pushes to main")
        ok = []
        for fname, _, jname, job in found:
            runs = run_text(job)
            if not E2E.search(runs):
                continue
            setup = (REPO / "scripts" / "setup").read_text(encoding="utf-8") if (REPO / "scripts" / "setup").exists() else ""
            virtual_display = "xvfb" in _dump(job).lower() or (
                re.search(r"(^|\s)scripts/setup\b", runs) is not None and "xvfb" in setup.lower()
            )
            if virtual_display:
                ok.append(f"{fname}:{jname}")
        self.assertTrue(
            ok,
            "the Linux gate job must also run the desktop E2E smoke test through the scripts "
            "(`scripts/test --e2e`) with a virtual display (Xvfb) available",
        )


class WindowsMacosJobsTest(unittest.TestCase):
    def _assert_platform(self, label: str, pred) -> None:
        found = platform_jobs(pred)
        self.assertTrue(found, f"no {label} job in .github/workflows/")
        runs = "\n".join(run_text(j) for _, _, _, j in found)
        names = " ".join(str(s.get("name", "")) for _, _, _, j in found for s in steps(j) if s.get("run"))
        self.assertRegex(runs, UNIT, f"{label}: no unit-test step (`scripts/test`)")
        self.assertRegex(runs, E2E, f"{label}: no desktop E2E smoke-test step (`scripts/test --e2e`)")
        build_steps = [
            s
            for _, _, _, j in found
            for s in steps(j)
            if s.get("run") and "build" in str(s.get("name", "")).lower() and "scripts/" in str(s.get("run"))
        ]
        self.assertTrue(build_steps, f"{label}: no named build step that calls a script (step names: {names})")

    # T03-AC2
    def test_t03_ac2_windows_job_builds_runs_unit_tests_and_the_desktop_e2e_smoke_test(self) -> None:
        self._assert_platform("Windows", _is_windows)

    # T03-AC2
    def test_t03_ac2_macos_job_builds_runs_unit_tests_and_the_desktop_e2e_smoke_test(self) -> None:
        self._assert_platform("macOS", _is_macos)

    # T03-AC2
    def test_t03_ac2_windows_and_macos_run_nightly_and_on_dispatch_never_on_push(self) -> None:
        found = platform_jobs(_is_windows) + platform_jobs(_is_macos)
        self.assertTrue(found, "no Windows or macOS jobs")
        for fname, wf, jname, _ in found:
            trig = triggers(wf)
            with self.subTest(job=f"{fname}:{jname}"):
                self.assertIn("schedule", trig, "Windows/macOS must run nightly (on: schedule)")
                crons = [c.get("cron") for c in (trig.get("schedule") or []) if isinstance(c, dict)]
                self.assertTrue(crons and all(crons), "the schedule needs a cron entry")
                for cron in crons:
                    fields = str(cron).split()
                    self.assertEqual(len(fields), 5, cron)
                    self.assertEqual(fields[2:], ["*", "*", "*"], f"nightly means once a day: {cron}")
                    self.assertNotIn("*", fields[1], f"nightly means a fixed hour: {cron}")
                self.assertIn("workflow_dispatch", trig, "Windows/macOS must be runnable by manual dispatch")
                for forbidden in ("push", "pull_request", "pull_request_target", "merge_group"):
                    self.assertNotIn(forbidden, trig, f"Windows/macOS must never run on {forbidden}")

    # T03-AC2
    def test_t03_ac2_nightly_skips_windows_and_macos_when_main_is_unchanged(self) -> None:
        found = platform_jobs(_is_windows) + platform_jobs(_is_macos)
        self.assertTrue(found, "no Windows or macOS jobs")
        for fname, wf, jname, job in found:
            with self.subTest(job=f"{fname}:{jname}"):
                needs = job.get("needs")
                needs = [needs] if isinstance(needs, str) else list(needs or [])
                self.assertTrue(needs, "expensive jobs must wait for a cheap 'did main change?' gate job")
                cond = str(job.get("if", ""))
                refs = re.findall(r"needs\.([\w-]+)\.outputs\.", cond)
                self.assertTrue(
                    refs, f"`if:` must use the gate job's output to skip an unchanged main (got {cond!r})"
                )
                self.assertIn(
                    "workflow_dispatch", cond, "a manual dispatch must run regardless of the change check"
                )
                for gate in refs:
                    self.assertIn(gate, needs)
                    gate_job = jobs(wf).get(gate) or {}
                    labels = job_runners(gate_job)
                    self.assertTrue(
                        labels and all(_is_linux(r) for r in labels),
                        f"the gate job {gate!r} must run on a cheap Linux runner, not {labels}",
                    )
                    self.assertTrue(gate_job.get("outputs"), f"the gate job {gate!r} must declare outputs")


class CachingAndTriggersTest(unittest.TestCase):
    # T03-AC3
    def test_t03_ac3_linux_job_caches_rust_and_pnpm(self) -> None:
        found = linux_gate_jobs()
        self.assertTrue(found, "no Linux `scripts/check --full` job on pushes to main")
        for fname, _, jname, job in found:
            with self.subTest(job=f"{fname}:{jname}"):
                rust = pnpm = False
                for s in steps(job):
                    uses = str(s.get("uses", "")).lower()
                    with_ = s.get("with") or {}
                    paths = _dump(with_.get("path", "")) if isinstance(with_, dict) else ""
                    if uses.startswith("swatinem/rust-cache@"):
                        rust = True
                    if uses.startswith("actions/cache@") and (".cargo" in paths or "target" in paths):
                        rust = True
                    if uses.startswith("actions/setup-node@") and isinstance(with_, dict) and with_.get("cache") == "pnpm":
                        pnpm = True
                    if uses.startswith("actions/cache@") and "pnpm" in paths:
                        pnpm = True
                self.assertTrue(rust, "the Linux job needs a Rust cache (Swatinem/rust-cache or actions/cache of ~/.cargo and target/)")
                self.assertTrue(pnpm, "the Linux job needs a pnpm store cache (setup-node `cache: pnpm` or actions/cache)")

    # T03-AC3
    def test_t03_ac3_docs_only_pushes_skip_the_build_jobs(self) -> None:
        workflows = load_workflows()
        gate_files = {f for f, _, _, _ in linux_gate_jobs()}
        self.assertTrue(gate_files, "no Linux `scripts/check --full` job on pushes to main")
        for fname in sorted(gate_files):
            wf = workflows[fname]
            with self.subTest(workflow=fname):
                self.assertFalse(
                    push_triggers_for(wf, ["docs/agentic/README.md", "docs/wayfinder/v1/map.md"]),
                    "a push touching only docs/ must not start the build jobs",
                )
                self.assertTrue(push_triggers_for(wf, ["crates/mail-core/src/lib.rs"]))
                self.assertTrue(push_triggers_for(wf, ["apps/desktop/src/main.tsx"]))
                self.assertTrue(push_triggers_for(wf, ["scripts/check"]))
                self.assertTrue(push_triggers_for(wf, [".github/workflows/" + fname]))
                self.assertTrue(
                    push_triggers_for(wf, ["docs/agentic/README.md", "crates/mail-core/src/lib.rs"]),
                    "a push touching docs and code must still build",
                )

    # T03-AC3
    def test_t03_ac3_a_newer_push_cancels_the_older_run_of_the_same_workflow(self) -> None:
        pushed = {f: wf for f, wf in load_workflows().items() if runs_on_push_to_main(wf)}
        self.assertTrue(pushed, "no workflow runs on pushes to main")
        for fname, wf in pushed.items():
            with self.subTest(workflow=fname):
                conc = wf.get("concurrency")
                self.assertIsInstance(conc, dict, "set workflow-level `concurrency:` with a group")
                group = str(conc.get("group", ""))
                self.assertIn("github.workflow", group, "the group must be per workflow")
                self.assertIn("github.ref", group, "the group must be per branch")
                self.assertIs(conc.get("cancel-in-progress"), True)


class DependabotTest(unittest.TestCase):
    # T03-AC4
    def test_t03_ac4_dependabot_covers_cargo_npm_and_actions_weekly_and_grouped(self) -> None:
        data = load_yaml(DEPENDABOT)
        self.assertEqual(data.get("version"), 2)
        updates = [u for u in (data.get("updates") or []) if isinstance(u, dict)]
        by_eco: Dict[str, List[Dict[str, Any]]] = {}
        for u in updates:
            by_eco.setdefault(str(u.get("package-ecosystem")), []).append(u)
        for eco in ("cargo", "npm", "github-actions"):
            with self.subTest(ecosystem=eco):
                self.assertIn(eco, by_eco, f"Dependabot does not cover {eco}")
                for u in by_eco[eco]:
                    self.assertTrue(u.get("directory") or u.get("directories"), f"{eco}: no directory")
                    self.assertEqual((u.get("schedule") or {}).get("interval"), "weekly", f"{eco}: not weekly")
                    groups = u.get("groups")
                    self.assertIsInstance(groups, dict, f"{eco}: updates are not grouped")
                    self.assertTrue(groups, f"{eco}: updates are not grouped")
                    for gname, g in groups.items():
                        self.assertTrue(
                            isinstance(g, dict) and (g.get("patterns") or g.get("dependency-type") or g.get("update-types")),
                            f"{eco}: group {gname!r} matches nothing",
                        )


PR_EVENTS = {
    "pull_request",
    "pull_request_target",
    "pull_request_review",
    "pull_request_review_comment",
    "issue_comment",
    "issues",
}


class ClaudeWorkflowsTest(unittest.TestCase):
    # T03-AC5
    def test_t03_ac5_pr_driven_claude_workflows_are_removed(self) -> None:
        offenders = []
        for fname, wf in load_workflows().items():
            text = (WORKFLOWS_DIR / fname).read_text(encoding="utf-8").lower()
            if "claude" not in text:
                continue
            hit = sorted(PR_EVENTS & set(triggers(wf)))
            if hit:
                offenders.append(f"{fname} ({', '.join(hit)})")
        self.assertEqual(offenders, [], "Claude workflows driven by pull requests or issues must be removed")

    # T03-AC5
    def test_t03_ac5_agentic_readme_says_the_pr_workflows_are_gone(self) -> None:
        text = AGENTIC_README.read_text(encoding="utf-8")
        flat = re.sub(r"\s+", " ", text)
        self.assertIsNone(
            re.search(r"(?i)stay dormant until configured", flat),
            "docs/agentic/README.md still describes the Claude workflows as present",
        )
        sentences = re.split(r"(?<=[.!?])\s+", flat)
        self.assertTrue(
            any(
                re.search(r"(?i)claude", s) and re.search(r"(?i)workflow", s) and re.search(r"(?i)\b(removed|deleted|no longer)\b", s)
                for s in sentences
            ),
            "docs/agentic/README.md must say the PR-driven Claude workflows were removed (main-only work)",
        )


class FailureLogTest(unittest.TestCase):
    # T03-AC6
    def test_t03_ac6_every_ci_step_that_runs_a_command_has_a_plain_name(self) -> None:
        unnamed = []
        for fname, _, jname, job in all_jobs():
            for idx, s in enumerate(steps(job)):
                if s.get("run") and not str(s.get("name") or "").strip():
                    unnamed.append(f"{fname}:{jname} step {idx + 1}: {str(s.get('run')).strip()[:60]!r}")
        self.assertEqual(unnamed, [], "every `run:` step needs a `name:` so the failing step is plain in the log")

    # T03-AC6
    def test_t03_ac6_gate_and_e2e_are_separate_named_steps_in_the_linux_job(self) -> None:
        found = linux_gate_jobs()
        self.assertTrue(found, "no Linux `scripts/check --full` job on pushes to main")
        for fname, _, jname, job in found:
            with self.subTest(job=f"{fname}:{jname}"):
                gate = [s for s in steps(job) if s.get("run") and FULL_GATE.search(str(s["run"]))]
                e2e = [s for s in steps(job) if s.get("run") and E2E.search(str(s["run"]))]
                self.assertTrue(gate and e2e)
                self.assertTrue(
                    all(s not in e2e for s in gate),
                    "run the full gate and the E2E smoke test as separate steps, so a failure names which one",
                )

    def _run_steps(self, env_extra: Dict[str, str]) -> Tuple[int, str]:
        bash = shutil.which("bash")
        if bash is None:
            self.skipTest("bash is not installed")
        script = (
            'source "$1/scripts/lib/common.sh"\n'
            'run_step "lint" false\n'
            'run_step "test" true\n'
            "finish_steps\n"
        )
        env = {k: v for k, v in os.environ.items() if not k.startswith("GITHUB_")}
        env.update(env_extra)
        proc = subprocess.run(
            [bash, "-c", script, "bash", str(REPO)],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            universal_newlines=True,
            env=env,
            cwd=str(REPO),
        )
        return proc.returncode, re.sub(r"\x1b\[[0-9;]*m", "", proc.stdout)

    # T03-AC6
    def test_t03_ac6_a_failing_script_step_is_named_in_the_summary(self) -> None:
        rc, out = self._run_steps({})
        self.assertNotEqual(rc, 0, out)
        summary = [line for line in out.splitlines() if re.search(r"(?i)failed", line)]
        self.assertTrue(any(re.search(r"\blint\b", line) for line in summary), out)
        self.assertFalse(any(re.search(r"\btest\b", line) for line in summary), out)

    # T03-AC6
    def test_t03_ac6_on_github_a_failing_step_raises_an_error_annotation_naming_it(self) -> None:
        rc, out = self._run_steps({"GITHUB_ACTIONS": "true", "CI": "true"})
        self.assertNotEqual(rc, 0, out)
        annotations = [line for line in out.splitlines() if line.startswith("::error")]
        self.assertTrue(
            any(re.search(r"\blint\b", line) for line in annotations),
            "on GitHub Actions a failed step must print an `::error` annotation naming it, "
            f"so it shows on the run summary; got:\n{out}",
        )
        self.assertFalse(any(re.search(r"\btest\b", line) for line in annotations), out)


if __name__ == "__main__":
    unittest.main()
