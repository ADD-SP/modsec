#!/usr/bin/env python3
"""Report whether the authorized local CRS tree can be tied to the pinned commit.

The supplied tree is treated as read-only. A matching name/version is not
proof of provenance; only an exact Git HEAD match is reported as verified.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

PINNED = "af4996c059bb1bdfc269f685b5c816d33027f242"


def inspect(root: Path) -> dict[str, object]:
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
    verified = head == PINNED and clean_worktree
    return {
        "schema": "crs-source-provenance-v1",
        "authorized_path": str(root),
        "required_commit": PINNED,
        "observed_git_head": head,
        "clean_worktree": clean_worktree,
        "git_status": status,
        "git_error": git_error,
        "status": "verified_commit" if verified else "held_provenance_unverified",
        "tree_file_count": len(files),
        "deterministic_tree_sha256": digest.hexdigest(),
        "note": "Tree fingerprint identifies these bytes but does not establish their upstream commit.",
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
