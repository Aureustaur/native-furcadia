#!/usr/bin/env python3
"""Check that the release files agree with Cargo.toml and Cargo.lock.

Check 1: packaging/flatpak/cargo-sources.json lists exactly the registry crates
that Cargo.lock uses. The Flatpak build fetches these crates and then builds
offline, so a stale list stops the build with "failed to select a version".

Check 2: a release tag names the version in Cargo.toml, so the package file
names, the app version and the release title all say the same thing.

Run it locally:

    python3 scripts/check_release_consistency.py
    python3 scripts/check_release_consistency.py --tag v3.4.0

The tag check also runs by itself in GitHub Actions, from GITHUB_REF_TYPE and
GITHUB_REF_NAME.
"""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CARGO_TOML = ROOT / "Cargo.toml"
CARGO_LOCK = ROOT / "Cargo.lock"
CARGO_SOURCES = ROOT / "packaging" / "flatpak" / "cargo-sources.json"
VENDOR_PREFIX = "cargo/vendor/"

REGENERATE_HINT = (
    "Regenerate the crate list and commit it with Cargo.lock:\n"
    "  curl -O https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/master/cargo/flatpak-cargo-generator.py\n"
    "  python3 -m pip install --user aiohttp toml tomlkit\n"
    "  python3 flatpak-cargo-generator.py Cargo.lock -o packaging/flatpak/cargo-sources.json"
)


def cargo_toml_version() -> str:
    """The version in the [package] table of Cargo.toml."""
    section = None
    for line in CARGO_TOML.read_text(encoding="utf-8").splitlines():
        stripped = line.strip()
        if stripped.startswith("["):
            section = stripped.strip("[]")
            continue
        if section == "package":
            match = re.match(r'version\s*=\s*"([^"]+)"', stripped)
            if match:
                return match.group(1)
    raise SystemExit(f"error: no version in the [package] table of {CARGO_TOML}")


def lock_registry_crates() -> set[str]:
    """Every crate from crates.io in Cargo.lock, as "name-version"."""
    crates: set[str] = set()
    name = version = source = None
    for line in CARGO_LOCK.read_text(encoding="utf-8").splitlines() + ["[[package]]"]:
        if line.startswith("[[package]]"):
            if name and version and source and source.startswith("registry+"):
                crates.add(f"{name}-{version}")
            name = version = source = None
            continue
        match = re.match(r'(name|version|source)\s*=\s*"([^"]*)"', line)
        if match:
            key, value = match.groups()
            if key == "name":
                name = value
            elif key == "version":
                version = value
            else:
                source = value
    return crates


def vendored_crates() -> set[str]:
    """Every crate the Flatpak crate list unpacks into cargo/vendor."""
    entries = json.loads(CARGO_SOURCES.read_text(encoding="utf-8"))
    crates: set[str] = set()
    for entry in entries:
        dest = entry.get("dest", "")
        if dest.startswith(VENDOR_PREFIX):
            crates.add(dest[len(VENDOR_PREFIX) :].rstrip("/"))
    return crates


def check_cargo_sources() -> list[str]:
    lock = lock_registry_crates()
    vendored = vendored_crates()
    problems = []
    for crate in sorted(lock - vendored):
        problems.append(
            f"Cargo.lock uses crate {crate}, but packaging/flatpak/cargo-sources.json does not list it"
        )
    for crate in sorted(vendored - lock):
        problems.append(
            f"packaging/flatpak/cargo-sources.json lists crate {crate}, but Cargo.lock does not use it"
        )
    if not problems:
        print(f"ok: cargo-sources.json lists all {len(lock)} crates from Cargo.lock")
    return problems


def check_tag(tag: str) -> list[str]:
    tag_version = tag[1:] if tag.startswith("v") else tag
    manifest_version = cargo_toml_version()
    if tag_version != manifest_version:
        return [
            f"tag {tag} does not match Cargo.toml version {manifest_version}; "
            "the release files and the package names use the Cargo.toml version"
        ]
    print(f"ok: tag {tag} matches Cargo.toml version {manifest_version}")
    return []


def main(argv: list[str]) -> int:
    tag = None
    if "--tag" in argv:
        index = argv.index("--tag")
        if index + 1 >= len(argv):
            raise SystemExit("error: --tag needs a tag name, for example --tag v3.4.0")
        tag = argv[index + 1]
    elif os.environ.get("GITHUB_REF_TYPE") == "tag":
        tag = os.environ.get("GITHUB_REF_NAME")

    problems = check_cargo_sources()
    if tag:
        problems += check_tag(tag)
    else:
        print("skip: tag check (no --tag, and this is not a tag push)")

    if not problems:
        return 0
    for problem in problems:
        print(f"error: {problem}", file=sys.stderr)
    if any("cargo-sources.json" in problem for problem in problems):
        print(f"\n{REGENERATE_HINT}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
