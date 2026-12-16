#!/usr/bin/env python3
"""Compare only fixed-profile load aggregates; never emits rule or ID data."""
import re
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NATIVE = ROOT / "verification/native-enrollment-accounting/probe.cpp"
def run(argv):
    return subprocess.run(argv, cwd=ROOT, text=True, capture_output=True, check=False)

def main():
    with tempfile.TemporaryDirectory(prefix="fixed-profile-") as temp:
        binary = Path(temp) / "native-probe"
        build = run(["c++", "-std=c++17", "-Wall", "-Wextra", "-Werror", str(NATIVE),
                     *subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True).split(),
                     "-lcrypto", "-o", str(binary)])
        native = run([str(binary), "--trusted-profile"]) if build.returncode == 0 else build
        rust = run(["cargo", "run", "--quiet", "--locked", "--manifest-path",
                    "verification/enrollment-readback/Cargo.toml", "--", "fixed-crs-load-only"])
        if native.returncode or rust.returncode:
            print("available=false failure=native_and_rust" if native.returncode and rust.returncode else
                  "available=false failure=native" if native.returncode else "available=false failure=rust")
            return 2
        n, r = native.stdout.strip(), rust.stdout.strip()
        def value(text, name):
            match = re.search(r"(?:^|\s)" + re.escape(name) + r"=(\[[^]]*\]|[^\s]+)", text)
            return match.group(1) if match else None
        fields = {
            "groups": (value(n,"unique_nonmarkers"), value(r,"groups")),
            "phase_counts": (value(n,"groups_by_phase"), value(r,"groups_by_phase")),
            "digest": (value(n,"ids_sha256"), value(r,"id_multiset_sha256")),
            "missing_ids": (value(n,"missing_ids"), value(r,"missing_ids")),
            "chain_starters": (value(n,"chains"), value(r,"chain_starters")),
            "engine_on": (value(n,"settings").split(",")[0] if value(n,"settings") else None, value(r,"engine_on")),
            "request_body_access": (value(n,"settings").split(",")[1] if value(n,"settings") else None, value(r,"request_body_access")),
            "request_body_limit": (value(n,"settings").split(",")[2] if value(n,"settings") else None, value(r,"request_body_limit")),
            "request_body_no_files_limit": (value(n,"settings").split(",")[3] if value(n,"settings") else None, value(r,"request_body_no_files_limit")),
            "response_body_access": (value(n,"settings").split(",")[4] if value(n,"settings") else None, value(r,"response_body_access")),
        }
        for key in ("engine_on", "request_body_access", "response_body_access"):
            native_value, rust_value = fields[key]
            fields[key] = (("true" if native_value == "On" else "false" if native_value == "Off" else native_value),
                           rust_value.lower().replace("some(", "").replace(")", ""))
        differences = [key for key, pair in fields.items() if None in pair or
                       (pair[0].strip("[]").replace(" ", "") != pair[1].strip("[]").replace(" ", "") if key == "phase_counts" else
                        pair[0].lower() != pair[1].lower().replace("some(","").replace(")",""))]
        print(f"available=true compared_fields={len(fields)} mismatch_count={len(differences)} differences={','.join(differences) or 'none'}")
        return bool(differences)

if __name__ == "__main__":
    raise SystemExit(main())
