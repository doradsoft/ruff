# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Install one wheel in a fresh environment and exercise its console command."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import venv
import zipfile
from pathlib import Path

(wheel,) = Path("dist").glob("ruffp-*.whl")
with zipfile.ZipFile(wheel) as archive:
    assert any(name.endswith("/licenses/LICENSE") for name in archive.namelist())
    assert not any(name.endswith(("/ruff", "/ruff.exe")) for name in archive.namelist())

with tempfile.TemporaryDirectory() as directory:
    venv.create(directory, with_pip=True)
    scripts = Path(directory) / ("Scripts" if os.name == "nt" else "bin")
    python = scripts / ("python.exe" if os.name == "nt" else "python")
    command = scripts / ("ruffp.exe" if os.name == "nt" else "ruffp")
    subprocess.run([python, "-m", "pip", "install", "--no-index", wheel], check=True)
    if sys.platform == "darwin":
        assert "universal2" in wheel.name
        subprocess.run(["lipo", command, "-verify_arch", "x86_64", "arm64"], check=True)
    subprocess.run([command, "--version"], check=True)
    help_text = subprocess.check_output([command, "check", "--help"], text=True)
    assert "--plugin" in help_text
    result = subprocess.run(
        [command, "check", "--isolated", "--output-format=json", "-"],
        input="import os\n",
        check=False,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 1 and json.loads(result.stdout)[0]["code"] == "F401", (
        result
    )
    plugin_checks = Path(__file__).with_name("check_plugins.py")
    subprocess.run([sys.executable, plugin_checks, command], check=True)
