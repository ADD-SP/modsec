#!/usr/bin/env python3
"""Paired local-file startup KAT using the public native and Rust producers."""
import os
from pathlib import Path
import struct
import subprocess
import tempfile

REPO = Path(__file__).resolve().parents[2]
NATIVE_SOURCE = REPO / "verification/crs_offline/native_runner.cpp"


def field(value: bytes) -> bytes:
    return struct.pack(">I", len(value)) + value


def native_frame(uri: bytes) -> bytes:
    return b"MRQ4" + field(b"GET") + field(uri) + field(b"HTTP/1.1") + field(b"127.0.0.1") + field(b"80") + struct.pack(">I", 0) + field(b"")


def native_sequence(*uris: bytes) -> bytes:
    return b"MRS1" + struct.pack(">I", len(uris)) + b"".join(native_frame(uri) for uri in uris)


def run(binary: Path, root: Path, uri: bytes) -> str:
    out = subprocess.run([str(binary), "--file-profile", str(root)], input=native_frame(uri), capture_output=True, check=False)
    assert out.returncode == 0, (out.returncode, out.stdout, out.stderr)
    return out.stdout.decode()


def rust(binary: Path, root: Path, uri_hex: str, label: str) -> str:
    frame = f"STAGE\t{label}\t474554\t{uri_hex}\t485454502f312e31\n"
    out = subprocess.run([str(binary), "--stage", "--file-profile", str(root)], input=frame.encode(), capture_output=True, check=False)
    assert out.returncode == 0, (out.returncode, out.stdout, out.stderr)
    return out.stdout.decode()


def main() -> None:
    with tempfile.TemporaryDirectory(prefix="modsec-file-pair-") as tmp:
        root = Path(tmp)
        (root / "a.conf").write_text('SecRule REQUEST_URI "@contains pear" "id:74001,phase:1,pass,msg:\'apple-label\'"\n')
        (root / "b.conf").write_text('SecRule REQUEST_URI "@contains pear" "id:74002,phase:1,pass,msg:\'banana-label\'"\n')
        profile = root / "main.conf"
        profile.write_text("SecRuleEngine On\nInclude a.conf\nInclude b.conf\n")
        native = root / "native_runner"
        flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", " modsecurity".strip()], text=True).split()
        subprocess.run([os.environ.get("CXX", "c++"), "-std=c++17", str(NATIVE_SOURCE), "-o", str(native), *flags], check=True)
        subprocess.run(["cargo", "build", "--locked", "-p", "modsec-unit-replay"], cwd=REPO, check=True)
        rustbin = REPO / "target/debug/modsec-unit-replay"

        def assert_pair(expected: str) -> None:
            # One producer invocation, one loaded ruleset, then two fresh transactions.
            n = subprocess.run([str(native), "--file-profile", str(profile)],
                               input=native_sequence(b"/pear", b"/plum"), capture_output=True)
            assert n.returncode == 0, (n.returncode, n.stdout, n.stderr)
            r = subprocess.run([str(rustbin), "--stage", "--file-profile", str(profile)],
                               input=("STAGE\tpear\t474554\t2f70656172\t485454502f312e31\n"
                                      "STAGE\tplum\t474554\t2f706c756d\t485454502f312e31\n").encode(),
                               capture_output=True)
            assert r.returncode == 0, (r.returncode, r.stdout, r.stderr)
            nout, rout = n.stdout.decode(), r.stdout.decode()
            # Both producers must report transaction-scoped startup facts before
            # phase observations; rule outcomes are not a substitute for these.
            for native_stage, stage_id in (("1", "pear"), ("2", "plum")):
                assert f"ENGINE_STATE\t{native_stage}\tinitial\tnative.getRuleEngineState\t1\tEnabled\n" in nout, nout
                assert f"ENGINE_STATE\t{stage_id}\tinitial\trust.rule_engine_mode_setting\tExplicit(On)\n" in rout, rout
                assert f"ENGINE_STATE\t{stage_id}\tinitial\trust.rule_engine_mode\tOn\n" in rout, rout
                assert rout.index(f"ENGINE_STATE\t{stage_id}\tinitial\trust.rule_engine_mode\tOn") < rout.index(f"STAGE\t{stage_id}\tHEADERS")
            native_ids = ",".join(line.split("\t")[1] for line in nout.splitlines() if line.startswith("rule\t"))
            rust_ids = next(line.split("\t", 4)[4] for line in rout.splitlines()
                            if line.startswith("STAGE\tpear\tHEADERS\t"))
            assert native_ids == expected, nout
            assert rust_ids == expected, rout
            assert "STAGE\tplum\tHEADERS\tContinue\t\n" in rout, rout
            assert "rule\t" not in nout.split("stage\t2", 1)[-1], nout
            assert "request\t" in nout and nout.count("request\t") == 2, nout

        assert_pair("74001,74002")

        # Omitted and explicit DetectionOnly are distinct configuration facts,
        # even when effective readback agrees. Measure both on benign fruit rules.
        for directive, expected_setting in (("", "PropertyNotSet"),
                                             ("SecRuleEngine DetectionOnly\n", "Explicit(DetectionOnly)")):
            profile.write_text(directive + "Include a.conf\nInclude b.conf\n")
            native_run = subprocess.run([str(native), "--file-profile", str(profile)],
                                        input=native_sequence(b"/pear"), capture_output=True)
            rust_run = subprocess.run([str(rustbin), "--stage", "--file-profile", str(profile)],
                                      input=b"STAGE\tstartup\t474554\t2f70656172\t485454502f312e31\n",
                                      capture_output=True)
            assert native_run.returncode == rust_run.returncode == 0, (native_run.stderr, rust_run.stderr)
            native_facts = [line for line in native_run.stdout.decode().splitlines()
                            if line.startswith("ENGINE_STATE\t")]
            rust_facts = [line for line in rust_run.stdout.decode().splitlines()
                          if line.startswith("ENGINE_STATE\t")]
            assert len(native_facts) == 1, native_facts
            assert len(rust_facts) == 2, rust_facts
            expected_native = ["3", "unavailable"] if not directive else ["2", "DetectionOnly"]
            assert native_facts[0].split("\t")[4:6] == expected_native, native_facts
            setting = next(line for line in rust_facts if "rule_engine_mode_setting" in line)
            effective = next(line for line in rust_facts if "rule_engine_mode\t" in line)
            assert setting.endswith("\t" + expected_setting), rust_facts
            assert effective.endswith("\tDetectionOnly"), rust_facts
            assert max(rust_run.stdout.index(line.encode()) for line in rust_facts) < rust_run.stdout.index(b"STAGE\tstartup\tHEADERS"), rust_run.stdout
            assert len([line for line in native_run.stdout.decode().splitlines()
                        if line.startswith("request\t")]) == 1, native_run.stdout
        profile.write_text("SecRuleEngine On\nInclude b.conf\nInclude a.conf\n")
        assert_pair("74002,74001")
        profile.write_text("SecRuleEngine On\nInclude absent.conf\n")
        for argv, data in [([str(native), "--file-profile", str(profile)], native_frame(b"/pear")), ([str(rustbin), "--stage", "--file-profile", str(profile)], b"STAGE\tfailed\t474554\t2f70656172\t485454502f312e31\n")]:
            failed = subprocess.run(argv, input=data, capture_output=True)
            assert failed.returncode != 0, failed.stdout
            assert b"absent.conf" in failed.stdout + failed.stderr
            assert b"request\t" not in failed.stdout and b"STAGE\tfailed\tHEADERS" not in failed.stdout


if __name__ == "__main__":
    main()
