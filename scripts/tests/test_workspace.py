"""The Cargo workspace layout (docs/wayfinder/v1/tickets/01-bootstrap-workspace.md)."""

from __future__ import annotations

import json
import shutil
import subprocess
import unittest
from pathlib import Path
from typing import Optional

REPO = Path(__file__).resolve().parents[2]


def find_cargo() -> Optional[str]:
    found = shutil.which("cargo")
    if found:
        return found
    fallback = Path.home() / ".cargo" / "bin" / "cargo"
    return str(fallback) if fallback.exists() else None


class WorkspaceTest(unittest.TestCase):
    # T01-AC1
    def test_t01_ac1_workspace_holds_a_ui_free_engine_and_the_tauri_app(self) -> None:
        cargo = find_cargo()
        if cargo is None:
            self.skipTest("cargo is not installed")
        out = subprocess.run(
            [cargo, "metadata", "--no-deps", "--format-version", "1"],
            cwd=str(REPO),
            check=True,
            stdout=subprocess.PIPE,
            universal_newlines=True,
        ).stdout
        packages = {
            Path(p["manifest_path"]).parent.relative_to(REPO).as_posix(): p
            for p in json.loads(out)["packages"]
        }

        self.assertIn("crates/mail-core", packages)
        self.assertIn("apps/desktop/src-tauri", packages)

        core = packages["crates/mail-core"]
        self.assertTrue(any("lib" in t["kind"] for t in core["targets"]), "mail-core is a library")
        self.assertEqual([d["name"] for d in core["dependencies"] if d["name"].startswith("tauri")], [])

        app = packages["apps/desktop/src-tauri"]
        tauri = [d for d in app["dependencies"] if d["name"] == "tauri"]
        self.assertEqual(len(tauri), 1)
        self.assertTrue(tauri[0]["req"].startswith("^2."), tauri[0]["req"])


if __name__ == "__main__":
    unittest.main()
