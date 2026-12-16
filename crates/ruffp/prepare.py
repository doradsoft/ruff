# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Stage wheel metadata without editing Ruff's release files."""

from __future__ import annotations

import shutil
import sys
from pathlib import Path

import tomllib

here = Path(__file__).resolve().parent
root = here.parents[1]
upstream = tomllib.loads((root / "pyproject.toml").read_text("utf-8"))["project"][
    "version"
]
manifest = tomllib.loads((root / "crates/ruff/Cargo.toml").read_text("utf-8"))
if manifest["package"]["version"] != upstream:
    raise ValueError("Ruff's Python and Rust release versions disagree")
version = f"{upstream}.post{int(sys.argv[1])}"
template = (here / "pyproject.toml.in").read_text("utf-8")
(here / "pyproject.toml").write_text(template.replace("0.0.0", version), "utf-8")
shutil.copyfile(root / "LICENSE", here / "LICENSE")
intro, marker, _ = (
    (root / "README.md").read_text("utf-8").partition("<!-- End ruffp -->")
)
if not marker or not intro.strip():
    raise ValueError("Missing ruffp introduction")
(here / "README.md").write_text(intro.strip() + "\n", "utf-8")
print(version)
