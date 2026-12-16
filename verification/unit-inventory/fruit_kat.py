#!/usr/bin/env python3
"""Run a bounded paired contains KAT using one immutable synthetic source.

Usage: python3 verification/unit-inventory/fruit_kat.py [--output-dir DIR]
仅使用本脚本创建的一份合成水果数据；不读取官方夹具。范围为 contains、streq、noMatch。
"""
import argparse
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import extract
import paired_report

CASES = [
    {"type": "op", "name": "contains", "param": "pear", "input": "ripe pear", "ret": 1},
    {"type": "op", "name": "contains", "param": "pear", "input": "ripe apple", "ret": 0},
    {"type": "op", "name": "streq", "param": "plum", "input": "plum", "ret": 1},
    {"type": "op", "name": "streq", "param": "plum", "input": "pear", "ret": 0},
    {"type": "op", "name": "noMatch", "param": "pear", "input": "plum", "ret": 0},
    {"type": "op", "name": "noMatch", "param": "pear", "input": "pear", "ret": 0},
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=pathlib.Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="fruit-kat-") as temp:
        root = pathlib.Path(temp) / "synthetic"
        path = root / "operators" / "fruit.json"
        path.parent.mkdir(parents=True)
        raw = (json.dumps(CASES, separators=(",", ":")) + "\n").encode()
        path.write_bytes(raw)  # written exactly once; both producers use these captured bytes
        cases = json.loads(raw)
        digest = hashlib.sha256(raw).hexdigest()
        _, _, discovery = extract.extract(root, "synthetic-fruit-kat-v1")

        # Native adapter is invoked only on explicit records from the captured source.
        spec = __import__("importlib.util", fromlist=["spec_from_file_location"])
        ref_spec = spec.spec_from_file_location("fruit_reference", HERE / "run_reference.py")
        reference = spec.module_from_spec(ref_spec)
        ref_spec.loader.exec_module(reference)
        reference.build_runner()
        def invoke(lines):
            return subprocess.run([str(reference.BINARY)], input="".join(lines).encode("ascii"),
                                  capture_output=True, check=True, cwd=reference.SOURCE / "test").stdout
        native_raw = reference.replay_cases([("operators/fruit.json", cases, "operators", digest, list(range(len(cases))), raw)], invoke)
        native_rows = []
        for row in native_raw:
            observed = row.get("raw_observation")
            # The assertion judgment is expected-vs-actual.  Preserve the
            # independently decoded protocol verdict as the measured value.
            raw_fields = observed.split("\t") if isinstance(observed, str) else []
            measured = (raw_fields[2] == "MATCH") if len(raw_fields) == 4 and raw_fields[2] in ("MATCH", "NO_MATCH") else None
            native_rows.append({"id": f"operators:{row['source']}#{row['ordinal']}", "category": "operators",
                "source": row["source"], "ordinal": row["ordinal"], "source_sha256": digest,
                "expected_raw": row["expected"], "expected": bool(row["expected"]),
                "observation": measured, "assertion": "pass" if row.get("status") == "pass" else "fail",
                "effective_input_hex": row["effective_input_hex"],
                "effective_param_hex": row["effective_param_hex"],
                "effective_input_sha256": hashlib.sha256(bytes.fromhex(row["effective_input_hex"])).hexdigest(),
                "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1", "adapter_error": None})

        rust_rows = []
        command = ["cargo", "run", "--manifest-path", str(ROOT / "verification/unit-replay/Cargo.toml"), "--locked", "--quiet"]
        raw_rust = []
        for ordinal, case in enumerate(cases):
            inp, param = case["input"].encode(), case["param"].encode()
            proc = subprocess.run(command, input=f"{case['name']}\t{inp.hex()}\t{param.hex()}\n".encode(),
                                  capture_output=True, cwd=ROOT)
            raw_rust.append({"ordinal": ordinal, "stdout": proc.stdout.hex(), "stderr": proc.stderr.hex(), "returncode": proc.returncode})
            if proc.returncode or proc.stdout not in (b"observed\t0\n", b"observed\t1\n"):
                raise RuntimeError(f"Rust producer framing/exit failure for case {ordinal}")
            actual = proc.stdout == b"observed\t1\n"
            rust_rows.append({"id": f"operators:operators/fruit.json#{ordinal}", "category": "operators",
                "source": "operators/fruit.json", "ordinal": ordinal, "source_sha256": digest,
                "expected_raw": case["ret"], "expected": bool(case["ret"]), "observation": actual,
                "assertion": "pass" if actual == bool(case["ret"]) else "fail",
                "effective_input_hex": inp.hex(), "effective_param_hex": param.hex(),
                "effective_input_sha256": hashlib.sha256(inp).hexdigest(),
                "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1", "adapter_error": None})

        native = {"side":"native", "producer":paired_report.PRODUCERS["native"], "source_sha256":"captured", "rows":native_rows}
        rust = {"side":"rust", "producer":paired_report.PRODUCERS["rust"], "source_sha256":"captured", "rows":rust_rows}
        report = paired_report.report(discovery, native, rust)
        control = paired_report.report(discovery, native, {**rust, "rows": rust_rows[:-1]})
        comps = report["comparisons"]
        assert len(comps) == len(cases) and all(c["status"] == "compared" and c["actuals_equal"] is True for c in comps), comps
        assert [r["identity"]["ordinal"] for r in report["accounting"]["declared_case_ledger"]] == list(range(len(cases)))
        assert any(c["status"] == "unavailable" and c["identity"][2] == len(cases)-1 for c in control["comparisons"])
        assert any(c["status"] == "compared" and c["identity"][2] == 0 for c in control["comparisons"])
        assert control["accounting"]["declared_case_ledger"][-1]["pair_disposition"] == "unavailable"
        if args.output_dir:
            args.output_dir.mkdir(parents=True, exist_ok=True)
            (args.output_dir / "source.json").write_bytes(raw)
            for name, data in (("discovery.json", discovery), ("native.rows.json", native),
                               ("rust.rows.json", rust), ("report.json", report), ("missing-control.json", control),
                               ("rust.raw.json", raw_rust)):
                (args.output_dir / name).write_text(json.dumps(data, indent=2, sort_keys=True)+"\n")
        print("fruit paired KAT passed: 6 compared synthetic operator cases; missing control isolated to final ordinal")


if __name__ == "__main__":
    main()
