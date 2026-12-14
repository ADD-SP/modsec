#!/usr/bin/env python3
"""Replay regression JSON records through the public Rust Engine adapter.

This is independent of run_batch.py/native runner. Original source records are
embedded verbatim in each indexed result; unsupported input is never a pass.
"""
import json
import pathlib
import subprocess
import sys

CRATE = pathlib.Path(__file__).with_name("rust-replay")


def hx(value):
    return value.encode("utf-8").hex()


def frame(case):
    if not isinstance(case, dict):
        raise ValueError("case_not_object")
    request = case.get("request")
    rules = case.get("rules")
    if not isinstance(request, dict) or not isinstance(rules, list):
        raise ValueError("missing_request_or_rules")
    method, uri, headers = request.get("method"), request.get("uri"), request.get("headers")
    if not isinstance(method, str) or not isinstance(uri, str) or not isinstance(headers, dict):
        raise ValueError("unsupported_request_method_uri_or_headers")
    if not all(isinstance(k, str) and isinstance(v, str) for k, v in headers.items()):
        raise ValueError("unsupported_header_value")
    if not all(isinstance(rule, str) for rule in rules):
        raise ValueError("unsupported_rule_value")
    # Preserve the original rule sequence and bytes (join only the syntax lines).
    source = "\n".join(rules) + "\n"
    fields = [hx(source), hx(method), hx(uri), str(len(headers))]
    for name, value in headers.items():
        fields.extend((hx(name), hx(value)))
    return "\t".join(fields)


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: run_rust_batch.py REGRESSION_DIRECTORY")
    root = pathlib.Path(sys.argv[1]).resolve()
    build = subprocess.run(["cargo", "build", "--quiet", "--manifest-path", str(CRATE / "Cargo.toml")],
                           text=True, capture_output=True)
    if build.returncode:
        print(build.stderr, file=sys.stderr)
        return build.returncode
    binary = CRATE.parents[2] / "target/debug/modsec-reference-regression-replay"
    # Keep one public-Engine process for the entire inventory. Each framed line
    # still creates an independent transaction in the adapter.
    runner = subprocess.Popen([str(binary)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, text=True, bufsize=1)
    totals = {"cases": 0, "replayed": 0, "unsupported": 0, "errors": 0}
    for path in sorted(root.rglob("*.json")):
        try:
            records = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, UnicodeError, json.JSONDecodeError) as e:
            print(json.dumps({"source": str(path), "disposition": "invalid_fixture", "reason": str(e)}))
            totals["errors"] += 1
            continue
        if not isinstance(records, list):
            print(json.dumps({"source": str(path), "disposition": "invalid_fixture_shape", "original": records}))
            totals["errors"] += 1
            continue
        for index, case in enumerate(records):
            source_id = f"{path}:{index}"
            original = json.dumps(case, ensure_ascii=False, separators=(",", ":"))
            try:
                wire = frame(case)
            except (ValueError, TypeError) as e:
                item = {"source": source_id, "disposition": "unsupported_input", "reason": str(e), "original": original}
                totals["unsupported"] += 1
            else:
                runner.stdin.write(wire + "\n")
                runner.stdin.flush()
                line = runner.stdout.readline().rstrip("\n")
                if not line.startswith(("observed\t", "error\t")):
                    item = {"source": source_id, "disposition": "adapter_error",
                            "stdout": line, "original": original}
                    totals["errors"] += 1
                else:
                    status, _, observation = line.partition("\t")
                    item = {"source": source_id, "disposition": "rust_observed" if status == "observed" else "rust_rejected",
                            "observation": observation, "original": original}
                    totals["replayed"] += 1
            totals["cases"] += 1
            print(json.dumps(item, sort_keys=True, ensure_ascii=False))
    runner.stdin.close()
    runner.wait()
    if runner.returncode:
        print(json.dumps({"disposition": "adapter_process_error",
                          "stderr": runner.stderr.read()}))
        totals["errors"] += 1
    print(json.dumps({"summary": totals}, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
