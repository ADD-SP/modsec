#!/usr/bin/env python3
"""Prepare pristine and instrumentable source copies from the pinned release archive."""
import argparse
import hashlib
import json
import posixpath
import tarfile
from pathlib import Path

EXPECTED_SHA256 = "f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50"


def extract_copy(archive: Path, destination: Path) -> None:
    destination.mkdir(parents=True, exist_ok=False)
    with tarfile.open(archive, "r:gz") as source:
        members = source.getmembers()
        root = Path(members[0].name).parts[0] if members else ""
        for member in members:
            parts = Path(member.name).parts
            unsafe_link = False
            if member.issym() or member.islnk():
                target = member.linkname if member.islnk() else posixpath.join(
                    posixpath.dirname(member.name), member.linkname)
                unsafe_link = posixpath.normpath(target).split("/")[0] != root
            if not parts or parts[0] != root or ".." in parts or unsafe_link:
                raise ValueError(f"unsafe or unexpected archive member: {member.name}")
        source.extractall(destination, members=members, filter="data")


def prepare(archive: Path, output: Path) -> int:
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    if digest != EXPECTED_SHA256:
        raise ValueError(f"archive SHA-256 mismatch: {digest}")
    if output.exists() and any(output.iterdir()):
        raise ValueError("output directory must be absent or empty")
    output.mkdir(parents=True, exist_ok=True)
    pristine = output / "pristine"
    instrumented = output / "instrumented"
    extract_copy(archive, pristine)
    extract_copy(archive, instrumented)
    manifest = {
        "upstream": "ModSecurity v3.0.17",
        "archive_sha256": digest,
        "pristine_source": "pristine",
        "instrumented_source": "instrumented",
        "instrumentation_applied": False,
        "warning": "The instrumented directory is an unmodified copy until a reviewed patch is applied.",
    }
    (output / "source-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    prepare(args.archive, args.output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
