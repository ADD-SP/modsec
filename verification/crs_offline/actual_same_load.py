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
    """Parse a complete known client record, retaining all observed aggregates."""
    def one(pattern, name, keys=None):
        # Count field labels independently of value validity: a good copy must
        # not hide a malformed second occurrence from the value regex.
        keys = keys or (name,)
        labels = re.findall(r"(?<!\S)(?:" + "|".join(map(re.escape, keys)) + r")=", output)
        if len(labels) != 1:
            raise RuntimeError("client omitted or duplicated required measurement: " + name)
        # A measurement is a complete whitespace-delimited client token.  Do
        # not accept a valid prefix (e.g. groups=12junk) as the observation.
        found = re.findall(pattern + r"(?=\s|$)", output)
        if len(found) != 1:
            raise RuntimeError("client omitted or contradicted required measurement: " + name)
        value = found[0]
        if isinstance(value, tuple):
            nonempty = [part for part in value if part]
            if len(nonempty) != 1: raise RuntimeError("malformed measurement: " + name)
            value = nonempty[0]
        return value.strip()

    instance = one(r"(?:^|\s)load_instance=([A-Za-z0-9_-]+)", "load_instance")
    raw = {}
    # Retain only exact, validated allowlisted aggregate lexemes from this
    # producer record; never retain the complete stdout record.
    def observed(key, pattern, aliases=None):
        aliases = aliases or (key,)
        raw[key] = one(pattern, key, aliases)
    if "engine_on" in output:
        values = {
            "groups": one(r"(?:^|\s)groups=(\d+)", "groups"),
            "groups_by_phase": one(r"(?:^|\s)groups_by_phase=\[([0-9, ]+)\]", "groups_by_phase"),
            "invalid_phase": one(r"(?:^|\s)invalid_phase=(\d+)", "invalid_phase"),
            "id_multiset_sha256": one(r"(?:^|\s)id_multiset_sha256=([0-9a-f]{64})", "id_multiset_sha256"),
            "missing_ids": one(r"(?:^|\s)missing_ids=(\d+)", "missing_ids"),
            "chain_starters": one(r"(?:^|\s)chain_starters=(\d+)", "chain_starters"),
            "retained_members_v1": one(r"(?:^|\s)retained_members_v1=(\d+)", "retained_members_v1"),
            "extent_histogram_v1": one(r"(?:^|\s)extent_histogram_v1=\{([^}]*)\}", "extent_histogram_v1"),
            "standalone_groups_v1": one(r"(?:^|\s)standalone_groups_v1=(\d+)", "standalone_groups_v1"),
        }
        for k in ("engine_on", "request_body_access", "request_body_limit",
                  "request_body_no_files_limit", "response_body_access"):
            values[k] = one(r"(?:^|\s)" + k + r"=Some\(([^()]*)\)", k)
        if values["engine_on"] not in ("true", "false") or values["request_body_access"] not in ("true", "false") or values["response_body_access"] not in ("true", "false"):
            raise RuntimeError("malformed effective setting")
        for key in ("request_body_limit", "request_body_no_files_limit"):
            setting = values[key]
            if not re.fullmatch(r"[0-9]+", setting):
                raise RuntimeError("malformed effective setting: " + key)
            if int(setting) > (1 << 64) - 1:
                raise RuntimeError("out-of-range effective setting: " + key)
        try:
            values["groups_by_phase"] = [int(x.strip()) for x in values["groups_by_phase"].split(",")]
            if not values["groups_by_phase"]: raise ValueError("empty phase array")
            for key in ("groups", "invalid_phase", "missing_ids", "chain_starters",
                        "retained_members_v1", "standalone_groups_v1"):
                values[key] = int(values[key])
            histogram = {}
            for item in values["extent_histogram_v1"].split(","):
                match = re.fullmatch(r"\s*(\d+)\s*:\s*(\d+)\s*", item)
                if not match:
                    raise ValueError("malformed extent histogram")
                extent, count = map(int, match.groups())
                if extent < 1 or count < 1 or extent in histogram:
                    raise ValueError("invalid retained extent histogram")
                histogram[extent] = count
            if (sum(histogram.values()) != values["groups"] or
                    sum(k * v for k, v in histogram.items()) != values["retained_members_v1"] or
                    histogram.get(1, 0) < values["standalone_groups_v1"]):
                raise RuntimeError("inconsistent retained extent aggregate")
            values["extent_histogram_v1"] = histogram
            if sum(values["groups_by_phase"]) + values["invalid_phase"] != values["groups"]:
                raise RuntimeError("inconsistent measurement: groups do not equal phase sum")
        except ValueError as exc:
            raise RuntimeError("malformed measurement: numeric aggregate") from exc
        for key in ("groups", "groups_by_phase", "invalid_phase", "id_multiset_sha256", "missing_ids", "chain_starters", "retained_members_v1", "extent_histogram_v1", "standalone_groups_v1",
                    "engine_on", "request_body_access", "request_body_limit", "request_body_no_files_limit", "response_body_access"):
            aliases = {"groups": ("groups",), "id_multiset_sha256": ("id_multiset_sha256",), "chain_starters": ("chain_starters",)}.get(key, (key,))
            pattern = {"groups_by_phase": r"(?:^|\s)groups_by_phase=(\[[0-9, ]+\])",
                       "engine_on": r"(?:^|\s)engine_on=(Some\([^()]*\))",
                       "request_body_access": r"(?:^|\s)request_body_access=(Some\([^()]*\))",
                       "request_body_limit": r"(?:^|\s)request_body_limit=(Some\([^()]*\))",
                       "request_body_no_files_limit": r"(?:^|\s)request_body_no_files_limit=(Some\([^()]*\))",
                       "response_body_access": r"(?:^|\s)response_body_access=(Some\([^()]*\))"}.get(key, r"(?:^|\s)"+re.escape(key)+r"=([^\s]+)")
            if key == "extent_histogram_v1":
                pattern = r"(?:^|\s)extent_histogram_v1=(\{[^}]*\})"
            observed(key, pattern, aliases)
        observed("load", r"(?:^|\s)load=(success)")
        observed("receipts", r"(?:^|\s)receipts=(\d+)")
        observed("id_buckets", r"(?:^|\s)id_buckets=(\d+)")
        values["raw_aggregates"] = raw
        return instance, values
    values = {
        "groups": int(one(r"(?:^|\s)unique_nonmarkers=(\d+)", "unique_nonmarkers")),
        "groups_by_phase": one(r"(?:^|\s)groups_by_phase=([0-9, ]+)", "groups_by_phase"),
        "invalid_phase": int(one(r"(?:^|\s)invalid_phase=(\d+)", "invalid_phase")),
        "id_multiset_sha256": one(r"(?:^|\s)ids_sha256=([0-9a-f]{64})", "ids_sha256"),
        "missing_ids": int(one(r"(?:^|\s)missing_ids=(\d+)", "missing_ids")),
        "chain_starters": int(one(r"(?:^|\s)chains=(\d+)", "chains")),
        "retained_members_v1": int(one(r"(?:^|\s)retained_members_v1=(\d+)", "retained_members_v1")),
        "extent_histogram_v1": one(r"(?:^|\s)extent_histogram_v1=([0-9:,]+)", "extent_histogram_v1"),
        "standalone_groups_v1": int(one(r"(?:^|\s)standalone_groups_v1=(\d+)", "standalone_groups_v1")),
    }
    try:
        values["groups_by_phase"] = [int(x.strip()) for x in values["groups_by_phase"].split(",")]
        if not values["groups_by_phase"]: raise ValueError("empty phase array")
        for key in ("groups", "invalid_phase", "missing_ids", "chain_starters"):
            values[key] = int(values[key])
        if sum(values["groups_by_phase"]) + values["invalid_phase"] != values["groups"]:
            raise RuntimeError("inconsistent measurement: groups do not equal phase sum")
        histogram = {}
        for item in values["extent_histogram_v1"].split(","):
            extent, count = map(int, item.split(":"))
            if extent < 1 or count < 1 or extent in histogram:
                raise ValueError("invalid retained extent histogram")
            histogram[extent] = count
        if (values["groups"] == 0 or sum(histogram.values()) != values["groups"] or
                sum(k * v for k, v in histogram.items()) != values["retained_members_v1"] or
                histogram.get(1, 0) < values["standalone_groups_v1"]):
            raise RuntimeError("inconsistent retained extent aggregate")
        values["extent_histogram_v1"] = histogram
    except ValueError as exc:
        raise RuntimeError("malformed measurement: numeric aggregate") from exc
    settings = one(r"(?:^|\s)settings=([A-Za-z0-9,]+)", "settings").split(",")
    if len(settings) != 5: raise RuntimeError("partial effective settings")
    if settings[0] not in ("On", "Off") or settings[1] not in ("On", "Off") or settings[4] not in ("On", "Off"):
        raise RuntimeError("malformed effective setting")
    if any(not item.isdigit() for item in settings[2:4]):
        raise RuntimeError("malformed effective setting")
    values.update(dict(zip(("engine_on", "request_body_access", "request_body_limit",
                           "request_body_no_files_limit", "response_body_access"), settings)))
    for key in ("groups", "groups_by_phase", "invalid_phase", "id_multiset_sha256", "missing_ids", "chain_starters", "retained_members_v1", "extent_histogram_v1", "standalone_groups_v1"):
        aliases = {"groups": ("unique_nonmarkers",), "id_multiset_sha256": ("ids_sha256",), "chain_starters": ("chains",)}.get(key, (key,))
        pat = {"groups_by_phase": r"(?:^|\s)groups_by_phase=([0-9, ]+)", "id_multiset_sha256": r"(?:^|\s)ids_sha256=([^\s]+)"}.get(key, r"(?:^|\s)"+re.escape(aliases[0])+r"=([^\s]+)")
        observed(key, pat, aliases)
    observed("settings", r"(?:^|\s)settings=([A-Za-z0-9,;]+)")
    observed("profile_loaded", r"(?:^|\s)profile_loaded=(-?\d+)")
    observed("marker_placements", r"(?:^|\s)marker_placements=(\d+)")
    observed("retained_members_v1", r"(?:^|\s)retained_members_v1=(\d+)")
    observed("extent_histogram_v1", r"(?:^|\s)extent_histogram_v1=([0-9:,]+)")
    observed("standalone_groups_v1", r"(?:^|\s)standalone_groups_v1=(\d+)")
    values["raw_aggregates"] = raw
    return instance, values


def launch(argv):
    proc = subprocess.run(argv, cwd=ROOT, text=True, capture_output=True, check=False)
    if proc.returncode:
        raise RuntimeError("fixed load client unavailable")
    return fields(proc.stdout)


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
    for producer, instance, observations in (
        ("rust", rust_id, rust_observations),
        ("native", native_id, native_observations)):
        receipts.append({"producer": producer, "run_id": run_id, "root": root,
            "declaration_sha256": declaration, "load_instance": instance,
            "observations": [observations], "native_read_receipts": None})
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
