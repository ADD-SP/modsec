#!/usr/bin/env python3
"""Replay original local regression JSON records and retain a source index."""
import json
import pathlib
import os
import tempfile
import subprocess
import sys
import hashlib


def failure_category(reason):
    if "reference rejected fixture rules" in reason:
        return "reference_load_rejection"
    if "expected HTTP " in reason and ", observed " in reason:
        return "http_assertion_mismatch"
    if "runner not found" in reason or "runner returned" in reason or "stage observations" in reason:
        return "adapter_runner_error"
    if "request setup failed" in reason or "header rejected" in reason or "body append failed" in reason:
        return "adapter_transaction_error"
    return "adapter_or_unclassified_error"

SINGLE = pathlib.Path(__file__).with_name("run_fixture.py")
PCRE_HELPER = pathlib.Path(__file__).with_name("pcre_match.cpp")
_pcre_binary = None


def child_output_evidence(value):
    """Return bounded, JSON-safe child output plus a digest of the full stream."""
    if value is None:
        return None
    if isinstance(value, bytes):
        raw = value
        rendered = value.decode("utf-8", errors="replace")
    else:
        rendered = str(value)
        raw = rendered.encode("utf-8", errors="surrogatepass")
    limit = 16_384
    # Slice the original byte stream first, then discard a partial UTF-8 code
    # point. This keeps the serialized snippet within the documented byte cap.
    snippet = raw[:limit].decode("utf-8", errors="ignore")
    return {"text": snippet, "truncated": len(raw) > limit,
            "sha256": hashlib.sha256(raw).hexdigest(), "bytes": len(raw)}


def pcre_search(pattern, subject):
    """Use the local reference runner's PCRE2 8-bit regex flavor."""
    global _pcre_binary
    if _pcre_binary is None:
        _pcre_binary = pathlib.Path(tempfile.gettempdir()) / "modsec-reference-pcre-match"
        if not _pcre_binary.exists():
            flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", "libpcre2-8"], text=True).split()
            subprocess.run(["g++", "-std=c++17", str(PCRE_HELPER), *flags, "-o", str(_pcre_binary)], check=True)
    encode = lambda value: value.hex()
    result = subprocess.run([str(_pcre_binary)], input=encode(pattern) + "\n" + encode(subject) + "\n",
                            text=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    if result.returncode == 2:
        raise ValueError("invalid PCRE2 pattern")
    if result.returncode == 3:
        raise ValueError("invalid byte framing")
    if result.returncode not in (0, 1):
        raise RuntimeError(f"PCRE2 matching failed: {result.returncode}")
    return result.returncode == 0


def compare_redirect_url(expected, stages):
    """Compare against an observed intervention URL; preserve absent evidence."""
    if not isinstance(stages, list) or not stages:
        return {"expected": expected, "assertion": "unavailable_evidence"}
    interventions = [stage for stage in stages if stage.get("intervention")]
    actual = interventions[-1].get("url", "") if interventions else ""
    return {"expected": expected, "actual": actual,
            "assertion": "matched" if actual == expected else "mismatch"}


def compare_log_predicate(expected, raw_base64):
    """Apply the fixture's regex to retained bytes without lossy decoding."""
    if not isinstance(raw_base64, str):
        return {"expected": expected, "assertion": "unavailable_evidence"}
    try:
        actual = __import__("base64").b64decode(raw_base64, validate=True)
        pattern = expected.encode("utf-8")
        matched = pcre_search(pattern, actual)
    except (ValueError, UnicodeError, subprocess.SubprocessError, OSError) as error:
        return {"expected": expected, "assertion": "malformed_input", "reason": str(error)}
    return {"expected": expected, "assertion": "matched" if matched else "mismatch"}


KNOWN_EXPECTATIONS = {"http_code", "parser_error", "debug_log", "error_log", "audit_log", "redirect_url"}


def account_expected_keys(expected, observation):
    """Return an explicit disposition for each fixture expectation, including unsupported keys."""
    if not isinstance(expected, dict):
        return {"expected": expected, "assertion": "malformed_input", "reason": "expected must be an object"}
    out = {}
    for key, value in expected.items():
        if key not in KNOWN_EXPECTATIONS:
            out[key] = {"expected": value, "assertion": "unknown_expectation"}
        elif key == "http_code":
            actual = observation.get("observed_http_code")
            valid = isinstance(value, int) and not isinstance(value, bool)
            out[key] = {"expected": value, "actual": actual,
                        "assertion": "malformed_input" if not valid else
                        "unavailable_evidence" if actual is None else
                        "matched" if actual == value else "mismatch"}
        elif key == "parser_error":
            out[key] = {"expected": value, "assertion": "not_evaluated"}
        elif key in ("debug_log", "error_log", "audit_log"):
            src = {"debug_log": "debug_log_raw_base64", "error_log": "server_log_raw_base64"}.get(key)
            if not isinstance(value, str):
                out[key] = {"expected": value, "assertion": "malformed_input"}
            elif src is None:
                out[key] = {"expected": value, "assertion": "unavailable_evidence"}
            else:
                out[key] = compare_log_predicate(value, observation.get(src))
        else:
            out[key] = compare_redirect_url(value, observation.get("stages")) if isinstance(value, str) else {
                "expected": value, "assertion": "malformed_input"}
    return out


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: run_batch.py REGRESSION_DIRECTORY")
    root = pathlib.Path(sys.argv[1]).resolve()
    if not root.is_dir():
        raise SystemExit(f"not a fixture directory: {root}")
    # Each source row contributes exactly once to one terminal class.  `observed`
    # means the requested predicate was checked and matched (or no supported
    # predicate was requested); it is not a claim that every fixture field was checked.
    totals = {"cases": 0, "observed": 0, "unhandled": 0, "failures": 0,
              "categories": {}}

    def count(item):
        status = item["status"]
        totals["cases"] += 1
        totals["failures" if status == "failure" else status] += 1
        category = item.get("category", status)
        totals["categories"][category] = totals["categories"].get(category, 0) + 1
    for path in sorted(root.rglob("*.json")):
        raw_source = None
        try:
            raw_source = path.read_bytes()
            records = json.loads(raw_source.decode("utf-8"))
        except (OSError, UnicodeError, json.JSONDecodeError) as error:
            print(json.dumps({"source": str(path), "source_root": str(root),
                              "relative_path": path.relative_to(root).as_posix(),
                              "source_sha256": hashlib.sha256(raw_source or b"").hexdigest(),
                              "failure_scope": "file", "status": "unhandled", "reason": str(error)}))
            count({"status": "unhandled", "category": "invalid_fixture_json"})
            continue
        if not isinstance(records, list):
            print(json.dumps({"source": str(path), "source_root": str(root),
                              "relative_path": path.relative_to(root).as_posix(),
                              "source_sha256": hashlib.sha256(raw_source or b"").hexdigest(),
                              "failure_scope": "file", "status": "unhandled", "reason": "root is not record list"}))
            count({"status": "unhandled", "category": "invalid_fixture_shape"})
            continue
        for index, record in enumerate(records):
            identity = {"source_root": str(root), "relative_path": path.relative_to(root).as_posix(),
                        "ordinal": index, "source_sha256": hashlib.sha256(raw_source).hexdigest(),
                        "failure_scope": "case"}
            source = f"{path}:{index}"
            try:
                result = subprocess.run([sys.executable, str(SINGLE), str(path), str(index)],
                                        text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                        timeout=300)
            except subprocess.TimeoutExpired as error:
                item = {"source": source, **identity, "status": "failure", "category": "child_timeout",
                        "execution": "timeout", "raw_case": record, "reason": "child timed out"}
                item["child_output"] = {"stdout": child_output_evidence(error.stdout),
                                         "stderr": child_output_evidence(error.stderr)}
                count(item)
                print(json.dumps(item, sort_keys=True)); continue
            except OSError as error:
                item = {"source": source, **identity, "status": "failure", "category": "child_launch_failure",
                        "execution": "not_started", "raw_case": record, "reason": str(error)}
                count(item)
                print(json.dumps(item, sort_keys=True)); continue
            # A completed native transcript is useful evidence even when the
            # fixture's HTTP predicate fails. The child's exit code remains
            # attached as evidence; transport/adapter errors have no JSON.
            try:
                parsed_child = json.loads(result.stdout) if result.stdout.strip() else None
            except json.JSONDecodeError:
                parsed_child = None
            if isinstance(parsed_child, dict) and "stages" in parsed_child:
                try:
                    observation = parsed_child
                    if not isinstance(observation, dict):
                        raise ValueError("child result is not a JSON object")
                except (json.JSONDecodeError, ValueError) as error:
                    item = {"source": source, **identity, "status": "failure", "category": "malformed_child_result",
                            "execution": "child_exit_zero_result_invalid", "raw_case": record,
                            "reason": str(error),
                            "child_output": {"stdout": child_output_evidence(result.stdout),
                                             "stderr": child_output_evidence(result.stderr)}}
                    count(item)
                    print(json.dumps(item, sort_keys=True)); continue
                item = {"source": source, **identity, "status": "observed", "execution": "child_result_valid",
                        "raw_case": record,
                        "observation": observation,
                        "child_exit_code": result.returncode,
                        "http_assertion": observation.get("http_assertion")}
                item["expected_key_dispositions"] = account_expected_keys(
                    record.get("expected", {}) if isinstance(record, dict) else {}, observation)
                item["unknown_expectation_keys"] = sorted(k for k, v in item["expected_key_dispositions"].items()
                                                          if v["assertion"] == "unknown_expectation")
                item["malformed_expectation_keys"] = sorted(k for k, v in item["expected_key_dispositions"].items()
                                                            if v["assertion"] == "malformed_input")
                for key, disposition in item["expected_key_dispositions"].items():
                    if disposition["assertion"] == "mismatch":
                        item.update({"status": "failure", "category": f"{key}_assertion_mismatch"})
                    elif disposition["assertion"] == "malformed_input":
                        item.update({"status": "unhandled", "category": "malformed_expectation"})
                if observation.get("http_assertion") == "mismatch":
                    item.update({"status": "failure", "category": "http_assertion_mismatch"})
                expected = record.get("expected", {}) if isinstance(record, dict) else {}
                parser_error = expected.get("parser_error") if isinstance(expected, dict) else None
                if isinstance(parser_error, str) and parser_error:
                    item.update({"status": "failure", "category": "expected_parser_error_but_loaded",
                                 "expected_parser_error_regex": parser_error,
                                 "actual_parser_error": None, "assertion": "mismatch"})
                else:
                    unavailable = {}
                    assertions = {}
                    log_sources = {"debug_log": "debug_log_raw_base64",
                                   "error_log": "server_log_raw_base64"}
                    for key in ("debug_log", "error_log", "audit_log"):
                        if key in expected:
                            source_key = log_sources.get(key)
                            result = (compare_log_predicate(expected[key], observation.get(source_key))
                                      if source_key else {"expected": expected[key],
                                                          "assertion": "unavailable_evidence",
                                                          "reason": "audit bytes are not exposed by the public API"})
                            assertions[key] = result
                            if result["assertion"] == "mismatch":
                                item.update({"status": "failure", "category": f"{key}_assertion_mismatch"})
                            elif result["assertion"] == "malformed_input":
                                item.update({"status": "failure", "category": f"{key}_malformed_predicate"})
                            elif result["assertion"] == "unavailable_evidence":
                                unavailable[key] = result
                    if "redirect_url" in expected:
                        # Upstream checks the URL attached to the transaction's
                        # disruptive intervention. Empty URL is observed negative
                        # evidence, not missing evidence.
                        result = compare_redirect_url(expected["redirect_url"], observation.get("stages"))
                        assertions["redirect_url"] = result
                        if result["assertion"] != "unavailable_evidence":
                            if result["assertion"] == "mismatch":
                                item.update({"status": "failure", "category": "redirect_url_assertion_mismatch"})
                        else:
                            unavailable["redirect_url"] = result
                    item["expected_assertions"] = unavailable
                    item["assertions"] = assertions
                    item["unverified_expected_fields"] = sorted(unavailable)
                    if item["status"] == "observed":
                        item["category"] = ("missing_assertion_evidence" if unavailable else
                                             "native_observation")
                    # Successful parser rejection is an observed, matched
                    # predicate, unlike a load rejection lacking that predicate.
                    if (item["status"] == "failure" and
                            item.get("category") == "expected_parser_error_match"):
                        item["status"] = "observed"
                # Count only after all predicates have had a chance to classify
                # the row; an assertion mismatch must never also count observed.
                count(item)
            else:
                message = result.stderr.strip()
                unsupported = message.startswith("unsupported ") or "native reference runner not found" in message
                is_load_rejection = "reference rejected fixture rules" in message
                item = {"source": source, **identity, "execution": "child_nonzero_exit",
                        "status": "unhandled" if unsupported else "failure",
                        "execution_disposition": "load_rejected" if is_load_rejection else
                        "adapter_unavailable" if unsupported else "execution_failed",
                        "expected_key_dispositions": {k: {"expected": v,
                            "assertion": "matched" if k == "parser_error" and is_load_rejection else "not_evaluated"}
                            for k, v in ((record.get("expected", {}) if isinstance(record, dict) and
                                          isinstance(record.get("expected", {}), dict) else {}).items())},
                        "raw_case": record, "reason": message,
                        "child_output": {"stdout": child_output_evidence(result.stdout),
                                         "stderr": child_output_evidence(result.stderr)}}
                if not unsupported:
                    category = failure_category(message)
                    if category == "reference_load_rejection":
                        expected = record.get("expected", {}) if isinstance(record, dict) else {}
                        parser_error = expected.get("parser_error") if isinstance(expected, dict) else None
                        actual = message.partition("parser_error=")[2]
                        item["actual_parser_error"] = actual
                        if isinstance(parser_error, str) and parser_error:
                            item["expected_parser_error_regex"] = parser_error
                            try:
                                matched = pcre_search(parser_error.encode("utf-8"), actual.encode("utf-8"))
                            except (ValueError, subprocess.SubprocessError, OSError) as error:
                                matched = None
                                item["assertion_error"] = f"invalid upstream regex: {error}"
                            item["assertion"] = ("matched" if matched else "mismatch" if matched is False
                                                  else "unvalidated")
                            item["category"] = ("expected_parser_error_match" if matched is True else
                                                 "expected_parser_error_mismatch" if matched is False else
                                                 "expected_parser_error_unvalidated")
                            if matched is True:
                                item["status"] = "observed"
                        else:
                            item["assertion"] = "missing"
                            item["category"] = "unexpected_reference_load_rejection"
                    else:
                        item["category"] = category
                count(item)
            print(json.dumps(item, sort_keys=True))
    print(json.dumps({"summary": totals}, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
