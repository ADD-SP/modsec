#!/usr/bin/env python3
"""Offline, synthetic ASCII factory dispatch controls; never reads official cases."""
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
CASES = (
    ("lowercase", "ApricoT", "apricot"),
    ("uppercase", "ApricoT", "APRICOT"),
    ("trim", "  Pear  ", "Pear"),
    ("hexEncode", "Pear", "50656172"),
    ("length", "Pear", "4"),
    ("none", "PeAr", "PeAr"),
    ("lowercasePear", "PeAr", "pear"),
    ("trimLeftPear", "  Pear  ", "Pear  "),
    ("LOWERCASE", "PeAr", "PeAr"),
    ("pear", "PeAr", "PeAr"),
    ("", "PeAr", "PeAr"),
    ("lowercase", "", ""),
)


def main():
    output = Path(sys.argv[1]).resolve()
    output.mkdir(parents=True, exist_ok=True)
    commands = []

    def run(label, command, data=None):
        commands.append({"label": label, "argv": command, "cwd": str(ROOT)})
        result = subprocess.run(command, input=data, cwd=ROOT, capture_output=True)
        (output / f"{label}.stdout").write_bytes(result.stdout)
        (output / f"{label}.stderr").write_bytes(result.stderr)
        (output / f"{label}.status").write_text(f"{result.returncode}\n")
        (output / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
        result.check_returncode()
        return result.stdout

    run("revision", ["git", "rev-parse", "HEAD"])
    run("rustc", ["rustc", "-Vv"])
    run("cargo", ["cargo", "-V"])
    run("compiler", ["g++", "--version"])
    run("reference-version", ["pkg-config", "--modversion", "modsecurity"])
    run("source-digests", ["sha256sum", "/opt/modsecurity-v3.0.17.tar.gz",
        "/opt/modsecurity-3.0.17/src/actions/transformations/transformation.cc",
        "verification/unit-inventory/reference_runner.cpp", "Cargo.lock"])
    (output / "build-environment.json").write_text(json.dumps({
        key: os.environ[key] for key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS",
            "CARGO_BUILD_TARGET", "CARGO_BUILD_RUSTFLAGS") if key in os.environ
    }, indent=2) + "\n")
    run("rust-build", ["cargo", "build", "--locked", "--offline", "-p", "modsec-unit-replay"])
    binary = output / "native-client"
    run("native-build", ["g++", "-std=c++17", "-I/opt/modsecurity-3.0.17",
        "-I/opt/modsecurity-3.0.17/test/common", "-I/usr/local/include",
        "verification/unit-inventory/reference_runner.cpp",
        "/opt/modsecurity-3.0.17/test/common/custom_debug_log.cc",
        "-L/usr/local/lib", "-lmodsecurity", "-Wl,-rpath,/usr/local/lib", "-o", str(binary)])
    rust_input = b""
    native_input = b""
    for i, (name, value, _) in enumerate(CASES):
        identity = f"id:factory-{i}"
        rust_input += f"{identity}\tfactory-transform-{name}\t{value.encode().hex()}\n".encode()
        native_input += ("\t".join(field.encode().hex() for field in
            (identity, "tfn", name, "", value, "0", value)) + "\n").encode()
    (output / "rust.requests.tsv").write_bytes(rust_input)
    (output / "native.requests.tsv").write_bytes(native_input)
    (output / "cases.json").write_text(json.dumps(CASES, indent=2) + "\n")
    rust = run("rust", [str(ROOT / "target/debug/modsec-unit-replay")], rust_input).decode().splitlines()
    native = run("native", [str(binary)], native_input).decode().splitlines()
    wanted_rust = [f"id:factory-{i}\t{expected.encode().hex()}" for i, (_, _, expected) in enumerate(CASES)]
    wanted_native = [f"id:factory-{i}\t{value.encode().hex()}\tOK\t{expected.encode().hex()}"
                     for i, (_, value, expected) in enumerate(CASES)]
    # Check both actual producers independently against known answers; identity
    # controls alone cannot establish that the named component was dispatched.
    assert rust == wanted_rust, (rust, wanted_rust)
    assert native == wanted_native, (native, wanted_native)
    (output / "result.json").write_text(json.dumps({
        "status": "passed", "executed_synthetic_controls": len(CASES),
        "official_cases": "held: not executed by this synthetic-only control",
        "scope": "factory name dispatch and observable output bytes only",
    }, indent=2) + "\n")


if __name__ == "__main__":
    main()
