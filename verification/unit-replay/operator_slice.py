#!/usr/bin/env python3
"""Account for the #1313 residuals; execute only reviewed ordinary fixtures.

This is not a native comparison or an unrestricted official-suite runner.
Unselected inputs and unobserved supplemental assertions remain explicitly held.
"""
import argparse
import base64
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess

import replay

NEW_OPERATORS = {"rxGlobal", "noMatch"}
HISTORICAL_UNSUPPORTED = {"rxGlobal", "noMatch", "verifyCC", "verifyssn", "verifysvnr",
                          "verifycpf", "geoLookup", "pmFromFile", "detectSQLi", "detectXSS"}
PARAMETER_ROWS = {("operators/ipMatch.json", 16),
                  *(('operators/validateByteRange.json', i) for i in (1, 2, 3))}
# Explicitly reviewed local ordinary functional examples only. Other original
# cases are retained byte-for-byte in the ledger, never submitted to a worker.
ORDINARY_ROWS = {*(('operators/noMatch.json', i) for i in range(3)),
                 *(('operators/rxGlobal.json', i) for i in
                   (0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 13, 14, 15, 16, 17, 18, 19, 20)),
                 *PARAMETER_ROWS}
MISSING_ENGINE = {"verifyCC", "verifyssn", "verifysvnr", "verifycpf", "geoLookup"}
PARAMETER_ERRORS = {"invalid_ipmatch_parameter", "invalid_byte_range_parameter"}


def disposition(name, identity):
    if identity == ("operators/ipMatch.json", 16):
        return "component_api_available_initialization_separate_from_evaluation"
    if identity in PARAMETER_ROWS:
        return "strict_public_parameter_error_unit_post_init_evaluation_held"
    if name in NEW_OPERATORS:
        return "resolved_python_allowlist_gap_boolean_only"
    if name in MISSING_ENGINE:
        return "held_engine_operator_not_implemented"
    if name == "pmFromFile":
        return "held_harness_resource_initialization_context"
    if name in {"detectSQLi", "detectXSS"}:
        return "held_harness_no_component_api_engine_transaction_available"
    return "held_unclassified"


def parse_outputs(raw, count, returncode=0):
    # Validate full batch framing before associating any observations by position.
    if returncode or not raw.endswith(b"\n") or raw.count(b"\n") != count or b"\r" in raw:
        raise RuntimeError("adapter failed or batch framing mismatch")
    outputs = []
    for record in raw[:-1].split(b"\n"):
        fields = record.split(b"\t")
        if (len(fields) == 4 and fields[0] == b"initialized" and fields[1] in (b"0", b"1")
                and fields[2] == b"observed" and fields[3] in (b"0", b"1")):
            outputs.append(dict(observation=fields[3] == b"1", adapter_error=None,
                                component_initialization=fields[1] == b"1"))
        else:
            outputs.append(replay.parse_stream_response(record + b"\n"))
    return outputs


def collect(snapshot, execute=False):
    rows, requests = [], []
    for meta, case, unavailable in replay.snapshot_rows(snapshot):
        identity = (meta["source"], meta["original_ordinal_zero_based"])
        if case.get("name") not in HISTORICAL_UNSUPPORTED and identity not in PARAMETER_ROWS:
            continue
        row = {"source": identity[0], "original_ordinal_zero_based": identity[1],
               "source_sha256": meta.get("source_sha256"), "case": case,
               "effective_input_hex": replay.upstream_input(case.get("input", "")),
               "effective_param_hex": replay.encode(case.get("param")),
               "conversion_evidence": "unit_test.cc:json2bin(input_only);param=YAJL_GET_STRING",
               "disposition": disposition(case.get("name"), identity),
               "execution": "held", "observation": None, "component_initialization": None,
               "boolean_assertion": "not_asserted", "supplemental_assertions": "held" if
               any(k in case for k in ("re_groups", "capture")) else "not_declared",
               "adapter_error": unavailable, "adapter_stdout_base64": None,
               "native_comparison": "held_not_executed"}
        if unavailable:
            row["disposition"] = "held_source_binding_unavailable"
        elif execute and identity in ORDINARY_ROWS:
            inp, param = row["effective_input_hex"], row["effective_param_hex"]
            if inp is None or param is None:
                row["adapter_error"] = "invalid_data_non_string_input_or_parameter"
            else:
                name = "component-ipMatch" if identity == ("operators/ipMatch.json", 16) else case["name"]
                requests.append((len(rows), f'{name}\t{inp}\t{param}\n'))
        rows.append(row)
    if requests:
        proc = subprocess.run(["cargo", "run", "--locked", "--quiet", "-p", "modsec-unit-replay"],
                              cwd=replay.ROOT, input="".join(r for _, r in requests).encode(),
                              capture_output=True, check=False)
        try:
            outputs = parse_outputs(proc.stdout, len(requests), proc.returncode)
        except RuntimeError:
            outputs = [{"observation": None, "adapter_error": "adapter_process_or_framing_error"}
                       for _ in requests]
        for (index, _), output in zip(requests, outputs):
            row = rows[index]
            row.update(output)
            row.update(adapter_stdout_base64=base64.b64encode(proc.stdout).decode(),
                       adapter_stderr=proc.stderr.decode(errors="replace"),
                       adapter_returncode=proc.returncode)
            if output["observation"] is not None and output["adapter_error"] is None:
                row["execution"] = ("component_evaluated_after_initialization_rejection" if
                                    output.get("component_initialization") is False else "boolean_observed")
                expected, error = replay.decode_expectation(row["case"].get("ret"))
                row["boolean_assertion"] = ("invalid_expectation" if error else
                    "pass" if output["observation"] == expected else "fail")
            elif output["adapter_error"] in PARAMETER_ERRORS:
                row["execution"] = "strict_public_initialization_rejected_unit_evaluation_held"
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-snapshot", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--execute-ordinary", action="store_true")
    args = parser.parse_args()
    rows = collect(args.source_snapshot, args.execute_ordinary)
    args.output.write_text("".join(json.dumps(row, sort_keys=True, ensure_ascii=True) + "\n" for row in rows))
    print(json.dumps({"rows": len(rows), "execution": dict(Counter(r["execution"] for r in rows)),
                      "boolean_assertions": dict(Counter(r["boolean_assertion"] for r in rows)),
                      "sha256": hashlib.sha256(args.output.read_bytes()).hexdigest()}, sort_keys=True))


if __name__ == "__main__":
    main()
