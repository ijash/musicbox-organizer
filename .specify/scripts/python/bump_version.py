#!/usr/bin/env python3
"""
SYNOPSIS
    bump_version.py [-h] [-v] [--dry-run] <major|minor|patch|X.Y.Z>

DESCRIPTION
    Update the package version in Cargo.toml and synchronize Cargo.lock.
    Use this script instead of manual version edits.

OPTIONS
    -h, --help      Show this help message and exit.
    -v, --version   Show script version and exit.
    --dry-run       Show the target version without modifying files.

EXAMPLES
    python3 .specify/scripts/python/bump_version.py major
    python3 .specify/scripts/python/bump_version.py minor
    python3 .specify/scripts/python/bump_version.py 2.0.0
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

SCRIPT_VERSION = "1.0.0"
VERSION_PATTERN = re.compile(r'^(version\s*=\s*")(\d+)\.(\d+)\.(\d+)(")', re.MULTILINE)
SEMVER_PATTERN = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")


def compute_next_version(current: tuple[int, int, int], target: str) -> str:
    major, minor, patch = current
    if target == "major":
        return f"{major + 1}.0.0"
    if target == "minor":
        return f"{major}.{minor + 1}.0"
    if target == "patch":
        return f"{major}.{minor}.{patch + 1}"
    if SEMVER_PATTERN.match(target):
        return target
    raise ValueError(
        f"Unsupported version target '{target}'. Use major, minor, patch, or X.Y.Z."
    )


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Bump the Cargo.toml package version and refresh Cargo.lock."
    )
    parser.add_argument(
        "target",
        help="Bump type (major, minor, patch) or explicit semantic version (X.Y.Z).",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Print the new version without changing Cargo.toml or Cargo.lock.",
    )
    parser.add_argument(
        "-v",
        "--version",
        action="version",
        version=f"%(prog)s {SCRIPT_VERSION}",
    )
    args = parser.parse_args()

    repo_root = Path(__file__).resolve().parents[3]
    cargo_toml = repo_root / "Cargo.toml"
    if not cargo_toml.is_file():
        print(f"Error: Cargo.toml not found at {cargo_toml}", file=sys.stderr)
        return 1

    content = cargo_toml.read_text(encoding="utf-8")
    match = VERSION_PATTERN.search(content)
    if not match:
        print("Error: Could not find package version in Cargo.toml", file=sys.stderr)
        return 1

    current_tuple = (int(match.group(2)), int(match.group(3)), int(match.group(4)))
    current_str = ".".join(str(x) for x in current_tuple)
    try:
        next_str = compute_next_version(current_tuple, args.target)
    except ValueError as err:
        print(f"Error: {err}", file=sys.stderr)
        return 1

    if args.dry_run:
        print(f"{current_str} -> {next_str} (dry-run)")
        return 0

    updated = VERSION_PATTERN.sub(rf"\g<1>{next_str}\g<5>", content, count=1)
    cargo_toml.write_text(updated, encoding="utf-8")

    result = subprocess.run(
        ["cargo", "update", "--offline", "-p", "musicbox-organizer"],
        cwd=repo_root,
        check=False,
    )
    if result.returncode != 0:
        print(
            "Error: Failed to update Cargo.lock via cargo update --offline.",
            file=sys.stderr,
        )
        return result.returncode

    print(f"Bumped musicbox-organizer version: {current_str} -> {next_str}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
