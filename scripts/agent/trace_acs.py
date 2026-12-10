#!/usr/bin/env python3
"""Trace acceptance criteria to tests.

Lists every criterion ID (T<nn>-AC<n>) of the closed tickets in docs/wayfinder/*/tickets/ with the test
files that mention it (as T02-AC1 or t02_ac1). Exits 1 when a closed criterion has no test.

Usage: scripts/agent/trace_acs.py
"""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path
from typing import Dict, Iterator, List, Set, Tuple

REPO = Path(__file__).resolve().parents[2]
ID = re.compile(r"(?<![A-Za-z0-9])T(\d+)[-_]AC(\d+)(?!\d)", re.IGNORECASE)
CRITERION = re.compile(r"^\s*-\s+(T\d+-AC\d+):", re.MULTILINE)
CLOSED = re.compile(r"\A---\n(?:(?!---\n).*\n)*?status:\s*closed\s*\n")
SKIP_DIRS = {".git", "node_modules", "target", "dist", "__pycache__", ".stryker-tmp"}


def is_test_file(path: str) -> bool:
    """Only tests count: Rust tests/ folders, Vitest, Playwright and WebdriverIO specs, Python tests."""
    folders, name = path.split("/")[:-1], path.rsplit("/", 1)[-1]
    if name.endswith(".rs"):
        return "tests" in folders
    if name.endswith(".py"):
        return "tests" in folders and name.startswith("test_")
    return re.search(r"\.(test|spec|e2e)\.[cm]?[jt]sx?$", name) is not None


def test_files() -> Iterator[Tuple[str, Path]]:
    for root, dirs, files in os.walk(str(REPO)):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
        for name in sorted(files):
            path = Path(root) / name
            relative = path.relative_to(REPO).as_posix()
            if is_test_file(relative):
                yield relative, path


def closed_criteria() -> List[str]:
    found: List[str] = []
    for ticket in sorted(REPO.glob("docs/wayfinder/*/tickets/*.md")):
        text = ticket.read_text(encoding="utf-8").replace("\r\n", "\n")
        if CLOSED.match(text):
            found.extend(CRITERION.findall(text))
    return found


def main() -> int:
    if sys.argv[1:]:
        print(__doc__)
        return 0 if sys.argv[1] in ("-h", "--help") else 2
    mentions: Dict[str, Set[str]] = {}
    for relative, path in test_files():
        for ticket, number in ID.findall(path.read_text(encoding="utf-8", errors="replace")):
            mentions.setdefault("T%s-AC%s" % (ticket, number), set()).add(relative)
    criteria = closed_criteria()
    missing = [c for c in criteria if c not in mentions]
    for criterion in criteria:
        print("%s: %s" % (criterion, ", ".join(sorted(mentions.get(criterion, []))) or "NO TEST"))
    if missing:
        print("criteria of closed tickets without a test: %s" % ", ".join(missing))
        return 1
    print("%d criteria of closed tickets, all with tests" % len(criteria))
    return 0


if __name__ == "__main__":
    sys.exit(main())
