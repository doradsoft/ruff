# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""End-to-end checks against the Rust example and a second independent executable."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

binary = Path(sys.argv[1]).resolve()
example = Path("target/debug/examples/no_assert").resolve()
if os.name == "nt":
    example = example.with_suffix(".exe")


def check(*args, source=None, status=1, output="json"):
    result = subprocess.run(
        [
            binary,
            "check",
            "--isolated",
            "--select=F",
            f"--output-format={output}",
            *args,
        ],
        input=source,
        check=False,
        encoding="utf-8",
        capture_output=True,
        timeout=30,
    )
    assert result.returncode == status, result
    if status == 2:
        return result.stderr
    return json.loads(result.stdout) if output == "json" else result.stdout


with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    sample = root / "test sample.py"
    plugin = ("--plugin", example)
    sample.write_text("def run(λ):\n    assert λ\n", "utf-8")
    # Prime the normal cache. The same file still needs a plugin check.
    assert check(root, status=0) == []
    (finding,) = check(*plugin, root)
    assert finding["code"] == "DEMO001"
    assert finding["location"] == {"row": 2, "column": 5}
    assert finding["end_location"] == {"row": 2, "column": 13}
    assert check(*plugin, sample) == [finding]
    assert check(*plugin, "-", source="# assert False\n", status=0) == []
    findings = check(*plugin, "-", source="import os\nassert False\n")
    assert [item["code"] for item in findings] == ["F401", "DEMO001"]
    for output in (
        "full",
        "concise",
        "grouped",
        "github",
        "gitlab",
        "junit",
        "pylint",
        "rdjson",
        "sarif",
        "azure",
        "json-lines",
    ):
        report = check(
            *plugin, "--preview", "-", source="import os\nassert False\n", output=output
        )
        assert "DEMO001" in report and "unused-import" in report, (output, report)
    sample.write_text("import os\nassert False\n", "utf-8")
    (fixed,) = check(*plugin, "--fix", sample)
    assert sample.read_text("utf-8") == "assert False\n"
    assert fixed["location"]["row"] == 1
    assert "--plugin" in check("--plugin", root / "missing", sample, status=2)

    if os.name != "nt":
        other = root / "another checker"
        other.touch(mode=0o755)

        def checker(body):
            other.write_text(
                "#!/usr/bin/env python3\nimport json, sys\n"
                "request = json.load(sys.stdin)\nassert request['method'] == 'check/v1'\n"
                + body
                + "\n",
                "utf-8",
            )

        checker('print(\'[{"code":"EXT9","message":"test","start":0,"end":1}]\')')
        both = (*plugin, "--plugin", other, sample)
        assert {entry["code"] for entry in check(*both)} == {"DEMO001", "EXT9"}
        assert len(check("--statistics", *both)) == 2
        sample.write_text("π = 1\n", "utf-8")
        for body, error in [
            ("sys.exit(7)", "exit status"),
            ("print('bad')", "invalid check/v1"),
            (
                'print(\'[{"code":"F401","message":"bad","start":0,"end":0}]\')',
                "built-in",
            ),
            ('print(\'[{"code":"EXT9","message":"bad","start":0,"end":1}]\')', "UTF-8"),
        ]:
            checker(body)
            assert error in check("--plugin", other, sample, status=2)
