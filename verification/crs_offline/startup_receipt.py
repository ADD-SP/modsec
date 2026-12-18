#!/usr/bin/env python3
"""Build a fail-closed, joined receipt from explicit_execution's retained report."""
from __future__ import annotations
import argparse
import json
from pathlib import Path

EXPECTED_RULES = 27
EXPECTED_CRS_COMMIT = "af4996c059bb1bdfc269f685b5c816d33027f242"
EXPECTED_MODSEC_ARCHIVE_SHA256 = "f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50"


def build(report: dict, report_dir: Path) -> dict:
    """Join observations without promoting source snapshots into read telemetry."""
    failures = []
    sources = report.get("sources_before", [])
    configs = [x for x in sources if x.get("role") == "configuration"]
    crs_rules = [x for x in configs if "/rules/" in x.get("path", "")]
    crs_setup = [x for x in configs if x.get("path", "").endswith("/crs-setup.conf.example")]
    recommended = [x for x in configs if x.get("path", "").endswith("/modsecurity.conf-recommended")]
    if len(crs_rules) != EXPECTED_RULES: failures.append(f"expected {EXPECTED_RULES} rule sources, got {len(crs_rules)}")
    if len(crs_setup) != 1 or len(recommended) != 1: failures.append("recommended configuration and CRS setup must each occur once")
    if report.get("source_snapshot_unchanged") is not True: failures.append("source snapshot changed during run")
    if report.get("profile_scope") != "recommended-plus-crs": failures.append("profile is not exact recommended-plus-crs")
    rust = report.get("rust_read_receipts", {})
    if rust.get("status") != "observed": failures.append("Rust loader read receipt is incomplete")
    native_raw = (report_dir / "native.stdout").read_bytes() if (report_dir / "native.stdout").is_file() else b""
    lines = native_raw.decode("utf-8", errors="replace").splitlines()
    loads = [x.split("\t", 2) for x in lines if x.startswith("LOAD\t")]
    diagnostics = []
    load = None
    if len(loads) != 1 or len(loads[0]) != 3:
        failures.append("native LOAD diagnostic absent, malformed, or duplicated")
    else:
        try:
            load = {"return_count": int(loads[0][1]), "parser_error_hex": loads[0][2]}
            diagnostics = bytes.fromhex(load["parser_error_hex"]).decode("utf-8", errors="replace").splitlines()
        except ValueError:
            failures.append("native LOAD count/diagnostic encoding malformed")
    config_rows = [x.split("\t") for x in lines if x.startswith("CONFIG\t")]
    native_config = {}
    for row in config_rows:
        if len(row) != 3 or row[1] in native_config:
            failures.append("native CONFIG malformed or duplicated")
        else: native_config[row[1]] = row[2]
    native_readbacks = report.get("clients", {}).get("native", {}).get("effective_readbacks", {})
    rust_readbacks = report.get("clients", {}).get("rust", {}).get("effective_readbacks", {})
    if native_readbacks.get("status") != "observed": failures.append("native public effective readbacks incomplete")
    if rust_readbacks.get("status") != "observed": failures.append("Rust public effective readbacks incomplete")
    equal = (native_readbacks.get("configuration") == rust_readbacks.get("configuration") and
             native_readbacks.get("tx_hex") == rust_readbacks.get("tx_hex"))
    return {
        "schema": "crs-effective-startup-receipt-v1",
        "status": "observed" if not failures else "held",
        "source_sha": report.get("source_sha"),
        "profile_scope": report.get("profile_scope"),
        "provenance": {"crs_release": "4.31.0", "crs_expected_commit": EXPECTED_CRS_COMMIT,
                       "crs_git_metadata_verified": False,
                       "modsecurity_release": "3.0.17",
                       "modsecurity_archive_sha256": EXPECTED_MODSEC_ARCHIVE_SHA256,
                       "archive_hash_claim": "task appendix provenance; verify separately in runtime environment"},
        "ordered_configuration_sources": configs,
        "auxiliary_sources": [x for x in sources if x.get("role") == "auxiliary"],
        "rust_read_receipt": rust,
        "native_loader": {"read_receipts": "unavailable: public v3.0.17 loader exposes no per-file read telemetry",
                          "load_record": load, "diagnostics": diagnostics,
                          "effective_configuration": native_config,
                          "effective_readbacks": native_readbacks},
        "rust_effective_readbacks": rust_readbacks,
        "reconciliation": {"configuration_readbacks_equal": native_readbacks.get("configuration") == rust_readbacks.get("configuration"),
                            "final_tx_readbacks_equal": native_readbacks.get("tx_hex") == rust_readbacks.get("tx_hex"),
                            "finite_readback_set_equal": equal,
                            "scope": "nine public configuration values and eight final TX members; not full effective semantics"},
        "failures": failures,
        "limits": ["source digest snapshots prove identity, not native file reads",
                   "native read receipts are unavailable, not inferred from successful loader return",
                   "load return count is not a rule-equivalence count",
                   "no §2.2 switch readiness or full compatibility claim"],
    }


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("report", type=Path, help="explicit_execution report.json")
    p.add_argument("output", type=Path)
    a = p.parse_args()
    result = build(json.loads(a.report.read_text()), a.report.parent)
    a.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    print(result["status"])
    if result["failures"]: raise SystemExit(1)

if __name__ == "__main__": main()
