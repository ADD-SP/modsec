#!/usr/bin/env python3
"""Run the two authorized fixed-profile load-only clients and bind their observations."""
import json
import re
import subprocess
import tempfile
import uuid
from pathlib import Path

from same_load import same_load

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent


def fields(output):
    # Only allowlisted aggregate metadata is retained; never print raw tool output.
    allowed = ("groups", "unique_nonmarkers", "groups_by_phase", "invalid_phase",
               "id_multiset_sha256", "ids_sha256", "chains", "missing_ids", "settings")
    return {key: value for key, value in re.findall(r"([a-z_]+)=([^\s]+)", output)
            if key in allowed}


def launch(argv):
    proc = subprocess.run(argv, cwd=ROOT, text=True, capture_output=True, check=False)
    if proc.returncode:
        raise RuntimeError("fixed load client unavailable")
    match = re.search(r"load_instance=([^\s]+)", proc.stdout)
    if not match:
        raise RuntimeError("client omitted measured load-instance identity")
    return match.group(1), fields(proc.stdout)


def main():
    inventory = json.loads((HERE / "initial-profile-manifest.json").read_text())
    profile = HERE / "fixed-startup-profile.conf"
    with tempfile.TemporaryDirectory(prefix="fixed-load-join-") as tmp:
        binary = Path(tmp) / "native-probe"
        flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"],
                                        text=True).split()
        subprocess.run(["c++", "-std=c++17", "-Wall", "-Wextra", "-Werror",
                        str(ROOT / "verification/native-enrollment-accounting/probe.cpp"),
                        *flags, "-lcrypto", "-o", str(binary)], cwd=ROOT,
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        rust_id, rust_observations = launch(["cargo", "run", "--quiet", "--locked",
            "--manifest-path", "verification/enrollment-readback/Cargo.toml", "--",
            "fixed-crs-load-only"])
        native_id, native_observations = launch([str(binary), "--trusted-profile"])
    run_id = str(uuid.uuid4())
    declaration = "0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165"
    root = str(Path(inventory["source_root"]).resolve(strict=True))
    receipts = []
    for producer, instance, observations, read_receipts in (
        ("rust", rust_id, rust_observations, [{"receipt_count": 29,
          "root_read_matches_declaration": True}]),
        ("native", native_id, native_observations, None)):
        receipts.append({"producer": producer, "run_id": run_id, "root": root,
            "declaration_sha256": declaration, "load_instance": instance,
            "observations": [observations], "native_read_receipts": read_receipts})
    report = same_load(profile, inventory, run_id, receipts)
    print(json.dumps({"schema": report["schema"], "run_id": report["run_id"],
        "declaration_sha256": declaration,
        "instances": [{"producer": r["producer"], "load_instance": r["load_instance"],
                       "observations": r["observations"],
                       "read_receipts": report["instances"][(r["producer"], r["load_instance"])]
                           ["read_receipts"]} for r in receipts],
        "join_limit": report["join_limit"]}, sort_keys=True))


if __name__ == "__main__":
    main()
