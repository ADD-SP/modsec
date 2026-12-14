#!/usr/bin/env python3
"""Replay tracked operator inventory through the Rust byte/numeric adapter."""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INVENTORY = ROOT / "verification/unit-inventory/cases.jsonl"
SUPPORTED = {"beginsWith", "contains", "endsWith", "within", "streq", "eq", "gt", "ge", "lt", "le"}


def encode(value):
    if not isinstance(value, str):
        return None
    return value.encode("utf-8").hex()


def rows():
    # Split only on JSONL's LF delimiter; str.splitlines also splits Unicode
    # NEL/line-separator characters that may occur inside JSON string data.
    for line in INVENTORY.read_text(encoding="utf-8").split("\n"):
        if not line:
            continue
        item = json.loads(line)
        if item["category"] != "operators":
            continue
        case = item["case"]
        yield item, case


def decode_expectation(raw):
    # The upstream fixtures encode booleans as JSON integers 0/1. Reject
    # Python's bool-as-int subclassing and all other JSON values explicitly.
    if type(raw) is int and raw in (0, 1):
        return bool(raw), None
    return None, "invalid_data_expectation"


def parse_stream_response(line, returncode=0):
    if returncode or not line:
        return {"observation": None, "adapter_error": "adapter_process_error"}
    if line in ("observed\t0", "observed\t1"):
        return {"observation": line == "observed\t1", "adapter_error": None}
    if line.startswith("observed\t"):
        return {"observation": None, "adapter_error": "malformed_adapter_output"}
    return {"observation": None, "adapter_error": line}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--mode", choices=("stream", "batch"), default="batch")
    args = parser.parse_args()
    entries = list(rows())
    requests, results = [], {}
    for index, (meta, case) in enumerate(entries):
        op, inp, param = case.get("name"), encode(case.get("input")), encode(case.get("param"))
        if op not in SUPPORTED:
            results[index] = {"observation": None, "adapter_error": "unsupported_operator"}
        elif inp is None or param is None:
            results[index] = {"observation": None, "adapter_error": "invalid_data_non_string_input_or_parameter"}
        else:
            requests.append((index, f"{op}\t{inp}\t{param}\n"))
    binary = ["cargo", "run", "--locked", "--quiet", "-p", "modsec-unit-replay"]
    if args.mode == "batch":
        proc = subprocess.run(binary, cwd=ROOT, input="".join(x[1] for x in requests), text=True, capture_output=True)
        if proc.returncode:
            raise RuntimeError(f"adapter failed ({proc.returncode}): {proc.stderr}")
        lines = proc.stdout.splitlines()
        if len(lines) != len(requests):
            raise RuntimeError(f"adapter output cardinality {len(lines)} != request count {len(requests)}")
        outputs = [line.split("\t", 1) for line in lines]
        for (index, _), output in zip(requests, outputs):
            if len(output) == 2 and output[0] == "observed" and output[1] in ("0", "1"):
                results[index] = {"observation": bool(int(output[1])), "adapter_error": None}
            else:
                results[index] = {"observation": None, "adapter_error": output[0]}
    else:
        for index, request in requests:
            proc = subprocess.run(binary, cwd=ROOT, input=request, text=True, capture_output=True)
            results[index] = parse_stream_response(proc.stdout.strip(), proc.returncode)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    counts = {"total": len(entries), "supported": 0, "unsupported": 0, "invalid_data": 0,
              "observed": 0, "assertion_pass": 0, "assertion_fail": 0, "missing": 0}
    with args.output.open("w", encoding="utf-8") as out:
        for index, (meta, case) in enumerate(entries):
            result = results.get(index, {"observation": None, "adapter_error": "missing_adapter_result"})
            observation = result["observation"]
            error = result["adapter_error"]
            expected_raw = case.get("ret")
            expected, expectation_error = decode_expectation(expected_raw)
            if expectation_error:
                error = expectation_error if error is None else f"{error};{expectation_error}"
                verdict = "invalid_expectation"
            else:
                verdict = ("pass" if observation == expected else "fail") if observation is not None else "not_asserted"
            counts["supported" if case.get("name") in SUPPORTED else "unsupported"] += 1
            if error and error.startswith("invalid_data"): counts["invalid_data"] += 1
            counts["observed"] += observation is not None
            counts["missing"] += error == "missing_adapter_result"
            counts["assertion_pass"] += verdict == "pass"
            counts["assertion_fail"] += verdict == "fail"
            out.write(json.dumps({"id": f"{meta['category']}:{meta['source']}#{meta['ordinal']}",
                "category": meta["category"], "source": meta["source"], "ordinal": meta["ordinal"],
                "case": case, "input": case.get("input"), "param": case.get("param"), "expected_raw": expected_raw,
                "expected": expected, "observation": observation, "assertion": verdict,
                "adapter_error": error}, ensure_ascii=True) + "\n")
    print(json.dumps({"mode": args.mode, **counts, "artifact": str(args.output)}, sort_keys=True))

if __name__ == "__main__":
    try: main()
    except (OSError, ValueError, RuntimeError) as exc:
        print(f"unit replay failed: {exc}", file=sys.stderr)
        sys.exit(2)
