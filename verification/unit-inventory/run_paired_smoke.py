#!/usr/bin/env python3
"""Run measured native and Rust UNIT producers on the same benign fruit files."""
import hashlib
import base64
import json
import pathlib
import subprocess
import sys
import tempfile
import shutil
import argparse

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import extract
import paired_report

CASES = [
    {"type": "op", "name": "contains", "param": "pear", "input": "ripe pear", "ret": 1},
    {"type": "op", "name": "contains", "param": "pear", "input": "ripe apple", "ret": 0},
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=pathlib.Path, help="persist complete run evidence here")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="paired-fruit-unit-") as tmp:
        work = pathlib.Path(tmp)
        fixture = work / "fixture"
        for branch in ("left", "right"):
            path = fixture / "operators" / branch / "fruit.json"
            path.parent.mkdir(parents=True)
            path.write_bytes((json.dumps(CASES, separators=(",", ":")) + "\n").encode())
        _, _, discovery = extract.extract(fixture, "synthetic-fruit-v1")
        native_path = work / "native.raw.jsonl"
        failures = []
        native_raw = []
        native_process = subprocess.run([sys.executable, str(HERE / "unit_smoke.py"), "--fixture-root", str(fixture),
                        "--output", str(native_path)], capture_output=True)
        native_raw.append({"process": "unit_smoke.py", "returncode": native_process.returncode,
            "stdout_base64": base64.b64encode(native_process.stdout).decode("ascii"),
            "stderr_base64": base64.b64encode(native_process.stderr).decode("ascii")})
        if native_path.exists():
            for number, line in enumerate(native_path.read_text(encoding="utf-8").splitlines(), 1):
                try:
                    native_raw.append(json.loads(line))
                except json.JSONDecodeError as error:
                    failures.append({"producer": "native", "source": None, "ordinal": None,
                        "status": "framing_failure", "detail": f"line {number}: {error}"})
        if native_process.returncode != 0:
            failures.append({"producer": "native", "source": None, "ordinal": None,
                "status": "process_failure", "returncode": native_process.returncode})
        native_rows = []
        native_process_raw = native_raw[0]
        for row in native_raw[1:]:
            identity = row["identity"]
            observation = row.get("raw_observation")
            if observation not in ("MATCH\t", "NO_MATCH\t"):
                raise RuntimeError(f"native producer observation unavailable: {observation!r}")
            native_rows.append({"id": f"operators:{identity['source']}#{identity['ordinal']}",
                "category": "operators", "source": identity["source"], "ordinal": identity["ordinal"],
                "source_sha256": identity["source_sha256"], "expected_raw": row["expected"],
                "expected": bool(row["expected"]), "observation": observation == "MATCH\t",
                "assertion": "pass" if row["comparison"] else "fail",
                "effective_input_hex": row["effective_input_hex"], "effective_param_hex": row["effective_param_hex"],
                "effective_input_sha256": hashlib.sha256(bytes.fromhex(row["effective_input_hex"])).hexdigest(),
                "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1", "adapter_error": None})

        command = ["cargo", "run", "--manifest-path", str(ROOT / "verification/unit-replay/Cargo.toml"),
                   "--locked", "--quiet"]
        rust_rows = []
        rust_raw = []
        for file in discovery["files"]:
            if file.get("status") != "discovered" or file.get("category") != "operators":
                continue
            source, digest = file["path"], file["sha256"]
            for ordinal, case in enumerate(json.loads((fixture / source).read_bytes())):
                inp, param = case["input"].encode(), case["param"].encode()
                request = f"contains\t{inp.hex()}\t{param.hex()}\n"
                measured = subprocess.run(command, input=request.encode(), capture_output=True, cwd=ROOT)
                try:
                    stdout = measured.stdout.decode("ascii")
                    stderr = measured.stderr.decode("utf-8", "replace")
                except UnicodeDecodeError as error:
                    stdout, stderr = measured.stdout.decode("ascii", "replace"), measured.stderr.decode("utf-8", "replace")
                    failures.append({"producer": "rust", "source": source, "ordinal": ordinal,
                        "status": "framing_failure", "detail": str(error)})
                lines = stdout.splitlines()
                rust_raw.append({"source": source, "ordinal": ordinal,
                    "stdout_base64": base64.b64encode(measured.stdout).decode("ascii"),
                    "stderr_base64": base64.b64encode(measured.stderr).decode("ascii"),
                    "returncode": measured.returncode})
                if measured.returncode != 0:
                    failures.append({"producer": "rust", "source": source, "ordinal": ordinal,
                        "status": "process_failure", "returncode": measured.returncode})
                    continue
                if len(lines) != 1 or lines[0] not in ("observed\t0", "observed\t1"):
                    failures.append({"producer": "rust", "source": source, "ordinal": ordinal,
                        "status": "framing_failure", "detail": repr(lines)})
                    continue
                observation = lines[0].endswith("1")
                rust_rows.append({"id": f"operators:{source}#{ordinal}", "category": "operators",
                    "source": source, "ordinal": ordinal, "source_sha256": digest,
                    "expected_raw": case["ret"], "expected": bool(case["ret"]), "observation": observation,
                    "assertion": "pass" if observation == bool(case["ret"]) else "fail",
                    "effective_input_hex": inp.hex(), "effective_param_hex": param.hex(),
                    "effective_input_sha256": hashlib.sha256(inp).hexdigest(),
                    "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1", "adapter_error": None})
        native = {"side": "native", "producer": paired_report.PRODUCERS["native"], "source_sha256": "rows", "rows": native_rows}
        rust = {"side": "rust", "producer": paired_report.PRODUCERS["rust"], "source_sha256": "rows", "rows": rust_rows}
        result = paired_report.report(discovery, native, rust)
        if args.output_dir:
            out = args.output_dir
            out.mkdir(parents=True, exist_ok=True)
            shutil.copytree(fixture, out / "fixture", dirs_exist_ok=True)
            (out / "native.raw.jsonl").write_text(json.dumps(native_process_raw, sort_keys=True) + "\n" +
                (native_path.read_text(encoding="utf-8") if native_path.exists() else ""), encoding="utf-8")
            (out / "discovery.json").write_text(json.dumps(discovery, indent=2, sort_keys=True) + "\n", encoding="utf-8")
            (out / "native.stream.json").write_text(json.dumps(native, indent=2, sort_keys=True) + "\n", encoding="utf-8")
            (out / "rust.stream.json").write_text(json.dumps(rust, indent=2, sort_keys=True) + "\n", encoding="utf-8")
            (out / "rust.raw.jsonl").write_text("".join(json.dumps(row, sort_keys=True) + "\n" for row in rust_raw), encoding="utf-8")
            (out / "terminal-failures.json").write_text(json.dumps(failures, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        if args.output_dir:
            (args.output_dir / "paired-report.json").write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        if failures:
            raise RuntimeError("paired fruit producer failure(s); evidence persisted: " + json.dumps(failures))
        comparisons = result["comparisons"]
        if len(comparisons) != 4 or any(row["status"] != "compared" or row["actuals_equal"] is not True for row in comparisons):
            raise RuntimeError("paired fruit KAT failed: " + json.dumps(comparisons))
        identities = [tuple(row["identity"]) for row in comparisons]
        if len(set(identities)) != 4 or {i[2] for i in identities} != {0, 1}:
            raise RuntimeError("source/ordinal identity coverage failed")
        print(json.dumps({"result": "passed", "source_files": 2, "rows_per_producer": 4,
                          "ordinal_coverage": [0, 1], "distinct_paths_same_basename": True,
                          "all_comparable": True, "actuals_equal": [r["actuals_equal"] for r in comparisons]}, sort_keys=True))


if __name__ == "__main__":
    main()
