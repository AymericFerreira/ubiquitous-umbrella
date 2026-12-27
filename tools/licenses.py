"""Writes the licenses of the Rust crates inside the Python package.

Run it after a change in Cargo.lock: python tools/licenses.py
With --check, it only tells if the file is up to date.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent
TARGET = ROOT / "python" / "THIRD-PARTY-LICENSES.txt"
# The package is built for these systems.
SYSTEMS = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
]


def crates_inside() -> dict[tuple[str, str], dict]:
    """Returns the crates that end up in the package, without build tools."""
    found = {}
    for system in SYSTEMS:
        command = ["cargo", "metadata", "--locked", "--format-version=1", f"--filter-platform={system}"]
        data = json.loads(subprocess.check_output(command, cwd=ROOT))
        packages = {p["id"]: p for p in data["packages"]}
        nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
        todo = [i for i, p in packages.items() if p["name"] == "ubiquitous-umbrella-python"]
        seen = set(todo)
        while todo:
            for dep in nodes[todo.pop()]["deps"]:
                is_normal = any(kind["kind"] is None for kind in dep["dep_kinds"])
                is_macro = any("proc-macro" in t["kind"] for t in packages[dep["pkg"]]["targets"])
                if is_normal and not is_macro and dep["pkg"] not in seen:
                    seen.add(dep["pkg"])
                    todo.append(dep["pkg"])
        for package in (packages[i] for i in seen):
            if package["source"]:
                found[package["name"], package["version"]] = package
    return found


def main() -> None:
    parts = ["The compiled part of this package contains these Rust crates.\n"]
    for (name, version), package in sorted(crates_inside().items()):
        folder = Path(package["manifest_path"]).parent
        files = sorted(
            f
            for f in folder.iterdir()
            if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"))
        )
        # One license is enough when there is a choice. MIT is the shortest.
        mit = [f for f in files if "MIT" in f.name.upper()]
        if "MIT" in package["license"] and " AND " not in package["license"] and mit:
            files = mit
        if not files:
            print(f"no license file: {name} {version} ({package['license']})", file=sys.stderr)
        parts.append(f"{'=' * 72}\n{name} {version}\n{package['license']}\n{package['repository']}\n")
        parts += [f.read_text(encoding="utf-8").strip() + "\n" for f in files]
    text = "\n".join(parts)
    if "--check" in sys.argv:
        if not TARGET.exists() or TARGET.read_text(encoding="utf-8") != text:
            sys.exit(f"{TARGET.name} is not up to date. Run: python tools/licenses.py")
        print(f"{TARGET.name} is up to date.")
    else:
        TARGET.write_text(text, encoding="utf-8", newline="\n")
        print(f"{text.count("=" * 72)} crates")


main()
