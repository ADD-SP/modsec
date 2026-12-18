#!/usr/bin/env python3
"""Offline, opt-in execution of immutable staged regression records.

No native engine is run. Results are Rust assertion evidence, never a claim of
reference compatibility. Unselected and unsupported records remain held by ID.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import subprocess
import sys

import adapt

REFERENCE_TEST_CWD = Path("/opt/modsecurity-3.0.17/test")

SHARED = Path(__file__).resolve().parents[1] / "reference-regression"
sys.path.insert(0, str(SHARED))
import run_rust_batch as bridge  # noqa: E402
import run_batch as matcher  # noqa: E402

PRELUDE = "SecDebugLogLevel 9\n"
PHASES = ["request_headers", "request_body", "response_headers", "response_body", "logging"]
LIMITATIONS = [
    "Rust host debug stream is bounded, not native CustomDebugLog: negative regex results are held",
    "Native reference is not run; audit observations are only actual Rust public serializer bytes",
    "No reference execution or compatibility conclusion",
    "Connection and URI setup use Request, not separately returning native phase calls",
]


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def eligibility(case):
    """Conservative inert grammar, not a general SecLang safety validator."""
    if not isinstance(case, dict):
        return "case_not_object"
    if case.get("enabled", 1) != 1:
        return "upstream_disabled"
    if case.get("resource"):
        return "resource_condition_unmapped"
    if set(case) - {"enabled", "version_min", "version_max", "title", "client", "server",
                    "request", "response", "expected", "rules", "url", "github_issue"}:
        return "unknown_case_control"
    # Version fields are retained but not silently interpreted as Rust versions.
    if case.get("version_min", 0) > 300017 or case.get("version_max", 0) not in (None, 0) and case["version_max"] < 300017:
        return "version_condition_not_v3_0_17"
    for name in ("client", "server", "request", "response"):
        if not isinstance(case.get(name, {}), dict):
            return "invalid_" + name
    if set(case.get("client", {})) - {"ip", "port"} or set(case.get("server", {})) - {"ip", "port"}:
        return "connection_or_hostname_unmapped"
    for name in ("client", "server"):
        obj = case.get(name, {})
        if not isinstance(obj.get("ip", ""), str) or type(obj.get("port", 0)) is not int:
            return "connection_type_unmapped"
        if "\0" in obj.get("ip", ""):
            return "cstring_connection_unmapped"
    for name in ("request", "response"):
        obj = case.get(name, {})
        for key in ("method", "uri", "protocol"):
            if key in obj and (not isinstance(obj[key], str) or "\0" in obj[key]):
                return "cstring_field_unmapped"
        try:
            pairs = bridge.ordered_header_pairs(obj.get("headers", []))
            if any("\0" in value for pair in pairs for value in pair):
                return "cstring_header_unmapped"
        except ValueError:
            return "headers_unmapped"
    if set(case.get("request", {})) - {"method", "uri", "headers", "body", "http_version"}:
        return "request_field_unmapped"
    if "http_version" in case.get("request", {}):
        return "http_version_lexical_token_not_staged"
    if set(case.get("response", {})) - {"headers", "body", "protocol"}:
        return "response_field_unmapped"
    if not isinstance(case.get("rules"), list) or not all(isinstance(r, str) for r in case["rules"]):
        return "invalid_rules"
    for rule in case["rules"]:
        if re.fullmatch(r"(?i:SecRuleEngine) (?:On|Off|DetectionOnly)", rule):
            continue
        # Only ordinary, bounded rules: no includes, hooks, persistence, files,
        # external resources, body processors, chains, or action expansion.
        m = re.fullmatch(r'(?i:SecRule) (REQUEST_METHOD|REQUEST_HEADERS|TX) "@(contains|streq) [a-zA-Z0-9 _-]*" "([^"\n]*)"', rule)
        if not m:
            return "rule_outside_inert_subset"
        for action in re.split(r",(?=(?:[^']*'[^']*')*[^']*$)", m[3]):
            if not re.fullmatch(r"(?:id:[0-9]+|phase:[1-5]|t:(?:none|lowercase)|pass|deny|nolog|log|status:[1-5][0-9]{2}|msg:'[a-zA-Z0-9 _.,%{}:!-]*')", action):
                return "action_outside_inert_subset"
    return None


def prepared_case(record):
    """Apply only upstream harness defaults, keeping original record untouched."""
    case = copy.deepcopy(record["metadata"])
    case["rules"] = [PRELUDE.rstrip("\n"), *case["rules"]]
    for name in ("client", "server"):
        obj = case.setdefault(name, {})
        obj.setdefault("ip", "")
        obj.setdefault("port", 0)
    request = case.setdefault("request", {})
    for key, default in (("method", ""), ("uri", ""), ("headers", []), ("body", [])):
        request.setdefault(key, default)
    # The source JSON number is not sufficient to reproduce the token passed
    # to the native API (e.g. 1.0 may be decoded as 1); require the immutable
    # lexical sidecar and preserve that exact spelling. Missing means upstream
    # default/empty, not a synthesized protocol version.
    request["http_version"] = record.get("request_http_version_token", "") or ""
    response = case.setdefault("response", {})
    response.setdefault("headers", [])
    response["body"] = [bridge.upstream_body_bytes(response.get("body", [])).decode("utf-8")]
    response.setdefault("protocol", "")
    response["status"] = 200
    return case


def evaluate(expected, actual, debug, pcre=matcher.pcre_search, audit=None):
    """Preserve each original predicate and exact subject; never pass a hold."""
    checks = {}
    completed = actual.get("kind") in ("acceptance", "rejection") and [s.get("stage") for s in actual.get("stages", [])] == PHASES
    defaults = {"debug_log": "", "http_code": 200, "error_log": "", "audit_log": "", "parser_error": ""}
    if not isinstance(expected, dict):
        return {"expected": {"expected": expected, "observed": None, "outcome": "held", "reason": "invalid_expected_object"}}
    for key, value in {**defaults, **expected}.items():
        check = {"expected": value, "explicit": key in expected, "observed": None, "outcome": "held"}
        checks[key] = check
        if not completed:
            check["reason"] = "execution_incomplete"
            continue
        if key == "http_code" and type(value) is int:
            statuses = [s["status"] for s in actual["stages"] if "status" in s]
            check["observed"] = statuses[-1] if statuses else 200
            check["outcome"] = "passed" if value == check["observed"] else "failed"
        elif key == "debug_log" and isinstance(value, str):
            check["observed"] = debug
            try:
                check["predicate_matched"] = pcre(value.encode(), debug.encode())
                check["predicate_outcome"] = "passed" if check["predicate_matched"] else "failed"
                check["outcome"] = "passed" if value == "" else "held"
                check["reason"] = "bounded_public_debug_not_native_CustomDebugLog"
            except (ValueError, RuntimeError) as error:
                check["reason"] = "predicate_error: " + str(error)
        elif key == "parser_error" and isinstance(value, str):
            check.update(observed="", outcome="passed" if not value else "failed")
        elif key in ("error_log", "audit_log") and value == "":
            # Empty PCRE2 search matches any stream; audit predicate is skipped
            # upstream when empty. This does not assert that logs are empty.
            check.update(outcome="passed", reason="upstream_empty_predicate", observed=None)
        elif key == "audit_log" and isinstance(value, str):
            if audit is None:
                check["reason"] = "audit_observation_unavailable"
                continue
            # The full replay bridge exposes bytes produced by the public Rust
            # serializer. Empty means the engine supplied no record; do not
            # replace it with fixture/reference text.
            check["observed"] = audit
            try:
                check["predicate_matched"] = pcre(value.encode(), audit.encode())
                check["predicate_outcome"] = "passed" if check["predicate_matched"] else "failed"
                check["outcome"] = "passed" if value == "" or check["predicate_matched"] else "failed"
            except (ValueError, RuntimeError) as error:
                check["reason"] = "predicate_error: " + str(error)
        else:
            check["reason"] = "assertion_stream_or_mapping_unavailable"
    return checks


def replay(record, executable, pcre=matcher.pcre_search):
    # Resolve against the caller's cwd before launching from the upstream cwd.
    executable = Path(executable).resolve()
    result = copy.deepcopy(record)
    result.update(assertion="held", held_reasons=[], checks={})
    reason = eligibility(record["metadata"])
    if reason:
        result["held_reasons"].append(reason)
        result["actual"] = {"status": "held"}
        return result
    try:
        case = prepared_case(record)
        frame = bridge.frame(case)
        result["execution"] = {"prelude": PRELUDE, "rules_source": bridge.engine_rule_source(case["rules"]), "frame": frame}
        child = subprocess.run([str(executable), "--regression-full-observations"], input=frame + "\n", text=True,
                               capture_output=True, timeout=30, check=False,
                               cwd=REFERENCE_TEST_CWD)
        result["raw"] = {"stdout": child.stdout, "stderr": child.stderr, "returncode": child.returncode}
        lines = child.stdout.splitlines()
        if child.returncode or len(lines) != 1 or len(lines[0].split("\t")) != 6:
            raise ValueError("bridge_process_or_framing_fault")
        status, observation, debug_hex, _messages, _classes, host_hex = lines[0].split("\t")
        debug = bytes.fromhex(debug_hex).decode("utf-8")
        host = bytes.fromhex(host_hex).decode("utf-8")
        audit_values = [line.split("\t", 1)[1] for line in host.splitlines() if line.startswith("audit_candidate\t")]
        audit_errors = [line.split("\t", 1)[1] for line in host.splitlines() if line.startswith("audit_error\t")]
        if len(audit_values) > 1 or len(audit_errors) > 1 or (audit_values and audit_errors):
            audit, audit_unavailable_reason = None, "audit_observation_duplicate_or_conflicting_framing"
        elif audit_errors:
            audit, audit_unavailable_reason = None, "audit_serializer_error"
        elif not audit_values:
            audit, audit_unavailable_reason = None, "audit_observation_missing"
        else:
            audit, audit_unavailable_reason = bytes.fromhex(audit_values[0]).decode("utf-8"), None
        if status == "observed":
            actual = bridge.parse_observation(observation)
        elif status == "load_error":
            actual = bridge.parse_load_error(observation)
        elif status == "execution_error":
            actual = bridge.parse_stage_error(observation)
        else:
            raise ValueError("bridge_frame_fault: " + observation)
        result["actual"] = actual
        result["logs"] = {"debug": debug, "debug_source": "public bounded Observer stream", "error": None, "audit": audit, "audit_source": "public serializer bytes"}
        result["checks"] = evaluate(record["expected"], actual, debug, pcre, audit)
        if audit_unavailable_reason:
            check = result["checks"].get("audit_log")
            if check is not None and check["outcome"] == "held":
                check["reason"] = audit_unavailable_reason
        # The old bridge supplies response status in advance. A request-stage
        # intervention changes the upstream r.status: never score that case.
        if any("status" in s for s in actual.get("stages", [])[:2]):
            result["held_reasons"].append("intervention_response_status_feedback_unmapped")
            for check in result["checks"].values():
                check["outcome"] = "held"
        result["held_reasons"].extend(f"{key}: {check.get('reason', 'mapping_unavailable')}"
                                      for key, check in result["checks"].items() if check["outcome"] == "held")
        outcomes = [c["outcome"] for c in result["checks"].values()]
        result["assertion"] = "failed" if "failed" in outcomes else "held" if "held" in outcomes else "passed"
        if actual.get("kind") not in ("acceptance", "rejection"):
            result["held_reasons"].append("engine_load_or_execution_observation;root_cause_unclassified")
    except (ValueError, TypeError, KeyError, OSError, subprocess.SubprocessError) as error:
        result["actual"] = {"status": "harness_fault", "diagnostic": str(error)}
        result["held_reasons"].append("harness_fault")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--execute", action="append", default=[], help="Explicit staged case ID; all others are held")
    parser.add_argument("--bridge", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True, help="New evidence directory")
    args = parser.parse_args()
    if not args.root.is_dir():
        parser.error("root must be an existing fixture directory")
    if args.output.resolve().is_relative_to(args.root.resolve()):
        parser.error("evidence output must be outside the official fixture root")
    args.output.mkdir(parents=True, exist_ok=False)
    (args.output / "inputs").mkdir()
    # Build the unchanged, source-pinned PCRE2 helper locally, never reuse a
    # process-global /tmp executable whose provenance is unknown.
    flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", "libpcre2-8"], text=True).split()
    command = ["g++", "-std=c++17", str(matcher.PCRE_HELPER), *flags, "-o", str(args.output / "pcre-match")]
    subprocess.run(command, check=True)
    matcher._pcre_binary = (args.output / "pcre-match").resolve()
    files, results, selected = [], [], set(args.execute)
    seen = set()
    for path in sorted(args.root.rglob("*.json")):
        entry, records = adapt.stage(path, args.root)
        entry["execution_disposition"] = "held_unless_explicit_case_result"
        files.append(entry)
        for failure in entry.get("case_failures", []):
            case_id = f"{entry['source']}#{failure['ordinal']}"
            seen.add(case_id)
            results.append({"case_id": case_id, "source": entry["source"], "ordinal": failure["ordinal"], "source_sha256": entry["sha256"],
                            "actual": {"status": "held"}, "assertion": "held",
                            "held_reasons": ["staging_failure: " + failure["error"]]})
        for record in records:
            seen.add(record["case_id"])
            if record["case_id"] in selected:
                destination = args.output / "inputs" / record["source"]
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes(path.read_bytes())
                results.append(replay(record, args.bridge.resolve()))
            else:
                record.update(actual={"status": "held"}, assertion="held", held_reasons=["not_selected_offline_scope"])
                results.append(record)
    results.sort(key=lambda r: (r["source"], r.get("ordinal", int(r["case_id"].rsplit("#", 1)[1]))))
    manifest = {"command": sys.argv, "sha": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
                "environment": {k: v for k, v in os.environ.items() if k.startswith(("CARGO", "RUST", "CC", "CXX"))},
                "platform": platform.platform(), "source_archive_sha256": digest("/opt/modsecurity-v3.0.17.tar.gz"),
                "cargo_lock_sha256": digest(Path(__file__).resolve().parents[2] / "Cargo.lock"),
                "g++": subprocess.check_output(["g++", "--version"], text=True),
                "pcre2_version": subprocess.check_output(["pkg-config", "--modversion", "libpcre2-8"], text=True).strip(),
                "rustc": subprocess.check_output(["rustc", "-Vv"], text=True), "python": sys.version,
                "bridge_sha256": digest(args.bridge), "matcher_command": command,
                "client_sources": {str(p.relative_to(Path(__file__).resolve().parents[2])): digest(p)
                                   for p in [Path(__file__).resolve(), Path(adapt.__file__).resolve(), SHARED / "run_rust_batch.py", SHARED / "run_batch.py", SHARED / "rust-replay/src/main.rs", matcher.PCRE_HELPER]},
                "limitations": LIMITATIONS, "unknown_selected_ids": sorted(selected - seen), "files": files}
    manifest["summary"] = {"file_count": len(files), "executed_case_ids": [r["case_id"] for r in results if "raw" in r],
                           "assertions": {status: sum(r["assertion"] == status for r in results) for status in ("passed", "failed", "held")},
                           "completion_claim": False}
    for source in manifest["client_sources"]:
        destination = args.output / "sources" / source
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes((Path(__file__).resolve().parents[2] / source).read_bytes())
    (args.output / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    (args.output / "results.jsonl").write_text("".join(json.dumps(r, ensure_ascii=True) + "\n" for r in results))
    if not files or selected - seen or any(r["actual"].get("status") == "harness_fault" for r in results):
        return 2
    return int(any(r["assertion"] == "failed" for r in results))


if __name__ == "__main__":
    raise SystemExit(main())
