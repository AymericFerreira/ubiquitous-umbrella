"""Runs the Python code of the lessons, and checks what it prints."""

import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
BLOCKS = [
    pytest.param(block, id=f"{path.name}-{number}")
    for path in sorted((ROOT / "doc").glob("*.md"))
    for number, block in enumerate(
        re.findall(r"^```python\n(.*?)^```", path.read_text(encoding="utf-8"), re.M | re.S), 1
    )
]


def expected_lines(block):
    """Returns what each print should give: its comment, without the remark
    after it."""
    comments = re.findall(r"^print\(.*\)  # (.*)$", block, re.M)
    return [re.split(r", but |, like |: ", comment)[0] for comment in comments]


@pytest.mark.parametrize("block", BLOCKS)
def test_code_of_the_lessons(block, capsys):
    if "scipy" in block:
        pytest.importorskip("scipy")
    exec(compile(block, "lesson", "exec"), {"__name__": "lesson"})
    printed = capsys.readouterr().out.splitlines()
    # A print in a loop has no comment on its line.
    if not re.search(r"^ +print\(", block, re.M):
        assert printed == expected_lines(block)
