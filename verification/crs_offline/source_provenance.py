#!/usr/bin/env python3
"""Verify CRS source provenance by exact Git checkout or pinned archive manifest.

The supplied tree is treated as read-only. A matching name/version is not
proof of provenance; verification requires an exact clean Git checkout or an
exact match to the pinned archive manifest.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

PINNED = "af4996c059bb1bdfc269f685b5c816d33027f242"
PINNED_ARCHIVE = "e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0"
PINNED_TREE = "994c0c04d75d1634eb18c9f6dbacc62d685c98a55e9ea0a26e8d4be59fdac2cc"
# Trusted digest of the CRS entries manifest in the operator-verified reference.
# The profile binds the archive; this independent pin prevents a substituted
# manifest from redefining the files accepted as that archive's export.
PINNED_MANIFEST = "e61dcc37d1616f3262c17d0f6129e233d1fb78a20e252ada0a640558a332adeb"


def inspect(root: Path, reference: Path = Path("/opt/crs-reference")) -> dict[str, object]:
    root = root.resolve()
    if not root.is_dir():
        raise ValueError(f"CRS source directory unavailable: {root}")
    try:
        head = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "--verify", "HEAD"],
            check=True, capture_output=True, text=True,
        ).stdout.strip()
        # A matching commit does not identify the bytes in a dirty worktree.
        # Include ignored files too because the fingerprint below includes them.
        status = subprocess.run(
            ["git", "-C", str(root), "status", "--porcelain", "--untracked-files=all", "--ignored=matching"],
            check=True, capture_output=True, text=True,
        ).stdout
        git_error = None
    except (OSError, subprocess.CalledProcessError) as error:
        head = None
        status = None
        git_error = str(error)
    files = sorted(p for p in root.rglob("*") if p.is_file() and ".git" not in p.parts)
    digest = hashlib.sha256()
    for path in files:
        rel = path.relative_to(root).as_posix().encode()
        content = path.read_bytes()
        digest.update(len(rel).to_bytes(8, "big"))
        digest.update(rel)
        digest.update(len(content).to_bytes(8, "big"))
        digest.update(hashlib.sha256(content).digest())
    clean_worktree = status == ""
    git_verified = head == PINNED and clean_worktree
    manifest_match = False
    manifest_error = None
    manifest_count = 0
    manifest_missing: list[str] = []
    manifest_changed: list[str] = []
    manifest_extra: list[str] = []
    manifest_sha = None
    profile_sha = None
    archive_pin = None
    try:
        profile = json.loads((reference / "profile.json").read_text())
        archive_pin = profile.get("crs_archive_sha256")
        if profile.get("crs_commit") != PINNED or archive_pin != PINNED_ARCHIVE:
            raise ValueError("profile does not bind the pinned CRS commit and archive digest")
        profile_sha = hashlib.sha256((reference / "profile.json").read_bytes()).hexdigest()
        manifest_bytes = (reference / "SHA256SUMS").read_bytes()
        manifest_sha = hashlib.sha256(manifest_bytes).hexdigest()
        if manifest_sha != PINNED_MANIFEST:
            raise ValueError("reference SHA256SUMS digest does not match the trusted manifest pin")
        expected: dict[str, str] = {}
        for line in manifest_bytes.decode().splitlines():
            file_digest, name = line.split(None, 1)
            name = name.lstrip("* ").strip()
            prefix = "/opt/owasp-crs-4.31.0/"
            if name.startswith(prefix): name = name[len(prefix):]
            elif name.startswith("/opt/crs-reference/"): continue
            elif name.startswith("/"): continue
            elif name.startswith("./"): name = name[2:]
            if name.startswith("/") or ".." in Path(name).parts or name in expected:
                raise ValueError("invalid or duplicate manifest path")
            expected[name] = file_digest
        manifest_count = len(expected)
        actual = {p.relative_to(root).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
                  for p in root.rglob("*") if p.is_file() and ".git" not in p.parts}
        manifest_missing = sorted(expected.keys() - actual.keys())
        manifest_extra = sorted(actual.keys() - expected.keys())
        manifest_changed = sorted(k for k in expected.keys() & actual.keys() if expected[k] != actual[k])
        manifest_match = not (manifest_missing or manifest_extra or manifest_changed)
    except (OSError, ValueError, KeyError, json.JSONDecodeError) as error:
        manifest_error = str(error)
    verified = git_verified or manifest_match
    return {
        "schema": "crs-source-provenance-v1",
        "authorized_path": str(root),
        "required_commit": PINNED,
        "observed_git_head": head,
        "clean_worktree": clean_worktree,
        "git_status": status,
        "git_error": git_error,
        "status": "verified_commit" if git_verified else "verified_pinned_archive_tree" if manifest_match else "held_provenance_unverified",
        "provenance_route": "clean_exact_git" if git_verified else "pinned_archive_manifest" if manifest_match else "unverified",
        "git_verified": git_verified,
        "archive_manifest_verified": manifest_match,
        "archive_sha256_profile_pin": archive_pin,
        "profile_sha256": profile_sha,
        "manifest_sha256": manifest_sha,
        "manifest_file_count": manifest_count,
        "manifest_error": manifest_error,
        "missing_files": manifest_missing,
        "changed_files": manifest_changed,
        "extra_files": manifest_extra,
        "tree_file_count": len(files),
        "deterministic_tree_sha256": digest.hexdigest(),
        "note": "Archive digest is bound by the reference profile; this worker report does not rehash the host archive. Manifest comparison establishes worker file equality, not direct Git proof or native per-file reads.",
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("root", nargs="?", default="/opt/owasp-crs-4.31.0")
    args = parser.parse_args()
    try:
        print(json.dumps(inspect(Path(args.root)), sort_keys=True, indent=2))
        return 0
    except (OSError, ValueError) as error:
        print(json.dumps({"status": "held_source_unavailable", "reason": str(error)}, sort_keys=True))
        return 2


if __name__ == "__main__":
    sys.exit(main())
