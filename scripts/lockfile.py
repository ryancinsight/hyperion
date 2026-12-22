#!/usr/bin/env python3
"""Regenerate or check `Cargo.lock` against the source set CI actually resolves.

Only the transport and photon Monte Carlo workspace packages are local. Registry dependencies have checksums, even
when an Atlas overlay on a developer workstation could replace them with
paths. Check that invariant in the index and verify resolution outside the
overlay before push.
# Usage

    scripts/lockfile.py --check         # verify the committed lock
    scripts/lockfile.py --check-staged  # fast index-only check, for pre-commit
    scripts/lockfile.py --regenerate    # rewrite it correctly (needs network)
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parent.parent
LOCKFILE = REPOSITORY / "Cargo.lock"
MANIFEST = REPOSITORY / "Cargo.toml"

def valid_sources(contents: str) -> bool:
    """Reject path overlays, Git overrides and incomplete registry locks."""
    try:
        packages = tomllib.loads(contents)["package"]
    except (KeyError, tomllib.TOMLDecodeError):
        return False
    if not isinstance(packages, list) or len(packages) < 3:
        return False
    roots = set()
    for package in packages:
        if not isinstance(package, dict):
            return False
        if "source" not in package:
            name = package.get("name")
            if not isinstance(name, str) or name in roots:
                return False
            roots.add(name)
        elif (package.get("source") != "registry+https://github.com/rust-lang/crates.io-index"
              or not isinstance(package.get("checksum"), str)
              or not re.fullmatch(r"[a-f0-9]{64}", package["checksum"])):
            return False
    return roots == {"hyperion-transport", "hyperion-photon-mc"}


def run_outside_the_overlay(arguments: list[str]) -> subprocess.CompletedProcess[str]:
    """Run cargo with a working directory outside the stack root.

    Cargo resolves `.cargo/config.toml` by walking up from the working
    directory, never from `--manifest-path`, so this is what excludes the
    overlay. Running from the repository itself would silently include it.
    """
    with tempfile.TemporaryDirectory() as neutral_directory:
        return subprocess.run(
            ["cargo", *arguments, "--manifest-path", str(MANIFEST)],
            cwd=neutral_directory,
            capture_output=True,
            # `text=True` alone decodes with the locale codepage. Cargo emits
            # UTF-8, so on a Windows console (cp1252) subprocess's reader thread
            # dies on the first byte it cannot map and the captured stream is
            # lost. The verdict survives -- it comes from `returncode` -- but the
            # message explaining a failure does not, which is the one moment it
            # is needed.
            encoding="utf-8",
            errors="replace",
            check=False,
        )


def check() -> int:
    if not LOCKFILE.is_file():
        print(f"error: {LOCKFILE} does not exist", file=sys.stderr)
        return 1

    if not valid_sources(LOCKFILE.read_text(encoding="utf-8")):
        print("error: expected registry dependencies outside Hyperion. "
              "Run scripts/lockfile.py --regenerate", file=sys.stderr)
        return 1

    completed = run_outside_the_overlay(
        ["metadata", "--locked", "--format-version", "1", "--all-features"]
    )
    if completed.returncode != 0:
        print(
            f"error: Cargo.lock is stale or could not resolve.\n{completed.stderr.strip()}",
            file=sys.stderr,
        )
        return 1
    print("Cargo.lock resolves under --locked with registry dependencies.")
    return 0


def check_staged() -> int:
    """Check the staged blob without running Cargo."""
    staged = subprocess.run(
        ["git", "diff", "--cached", "--name-only", "--", "Cargo.lock"],
        capture_output=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
    if staged.returncode != 0:
        return 1
    if not staged.stdout.strip():
        return 0

    blob = subprocess.run(
        ["git", "show", ":Cargo.lock"],
        capture_output=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
    if blob.returncode != 0:
        return 1

    if valid_sources(blob.stdout):
        return 0
    print("error: staged Cargo.lock has invalid registry sources. "
          "Run scripts/lockfile.py --regenerate and stage again.", file=sys.stderr)
    return 1


def regenerate() -> int:
    completed = run_outside_the_overlay(["generate-lockfile"])
    if completed.returncode != 0:
        print(f"error: regeneration failed:\n{completed.stderr.strip()}", file=sys.stderr)
        return 1
    print("Cargo.lock regenerated outside the overlay.")
    return check()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true", help="verify the committed lock")
    mode.add_argument("--regenerate", action="store_true", help="rewrite the lock correctly")
    mode.add_argument(
        "--check-staged",
        action="store_true",
        help="fast structural check of the staged lock, for pre-commit",
    )
    arguments = parser.parse_args()
    if arguments.regenerate:
        return regenerate()
    if arguments.check_staged:
        return check_staged()
    return check()


if __name__ == "__main__":
    raise SystemExit(main())
