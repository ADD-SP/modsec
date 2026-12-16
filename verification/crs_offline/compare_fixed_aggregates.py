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
            # Preserve only allowlisted aggregate fields from whichever producer
            # succeeded; never print arbitrary stderr/stdout (which may contain IDs).
            def safe_aggregates(output, names):
                return {name: value(output, name) for name in names}

            def value(output, name):
                match = re.search(r"(?:^|\s)" + re.escape(name) + r"=([^\s]+)", output)
                return match.group(1) if match else "unavailable"

            native_names = ("unique_nonmarkers", "groups_by_phase", "invalid_phase", "ids_sha256",
                            "missing_ids", "chains", "settings")
            rust_names = ("groups", "groups_by_phase", "invalid_phase", "id_multiset_sha256",
                          "missing_ids", "chain_starters", "engine_on", "request_body_access",
                          "request_body_limit", "request_body_no_files_limit", "response_body_access")
            print(f"available_native={str(native.returncode == 0).lower()} "
                  f"available_rust={str(rust.returncode == 0).lower()} "
                  f"native_unavailable_fields={','.join(native_names) if native.returncode else 'none'} "
                  f"rust_unavailable_fields={','.join(rust_names) if rust.returncode else 'none'}")
            if native.returncode == 0:
                print("native_aggregates=" + str(safe_aggregates(native.stdout, native_names)))
            if rust.returncode == 0:
                print("rust_aggregates=" + str(safe_aggregates(rust.stdout, rust_names)))
            return 2
        n, r = native.stdout.strip(), rust.stdout.strip()
        def value(text, name):
            match = re.search(r"(?:^|\s)" + re.escape(name) + r"=(\[[^]]*\]|[^\s]+)", text)
            return match.group(1) if match else None
        fields = {
            "groups": (value(n,"unique_nonmarkers"), value(r,"groups")),
            "phase_counts": (value(n,"groups_by_phase"), value(r,"groups_by_phase")),
            "invalid_phase": (value(n,"invalid_phase"), value(r,"invalid_phase")),
            "digest": (value(n,"ids_sha256"), value(r,"id_multiset_sha256")),
            "missing_ids": (value(n,"missing_ids"), value(r,"missing_ids")),
            "chain_starters": (value(n,"chains"), value(r,"chain_starters")),
            "retained_members_v1": (value(n,"retained_members_v1"), value(r,"retained_members_v1")),
            "standalone_groups_v1": (value(n,"standalone_groups_v1"), value(r,"standalone_groups_v1")),
            "extent_histogram_v1": (value(n,"extent_histogram_v1"), value(r,"extent_histogram_v1")),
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
        def normalize(key, item):
            text = item.lower().replace("some(", "").replace(")", "")
            if key == "phase_counts":
                return text.strip("[]").replace(" ", "")
            if key == "extent_histogram_v1":
                return re.sub(r"[{}\s]", "", text)
            return text
        differences = [key for key, pair in fields.items() if None in pair or
                       normalize(key, pair[0]) != normalize(key, pair[1])]
        invalid = any(pair[0] != "0" for pair in (fields["invalid_phase"],))
        detail = ",".join(f"{key}:{fields[key][0]}!={fields[key][1]}" for key in differences) or "none"
        print(f"available_native=true available_rust=true compared_fields={len(fields)} "
              f"mismatch_count={len(differences)} differences={detail} "
              f"coverage={'incomplete' if invalid else 'complete'}")
        return bool(differences) or invalid

if __name__ == "__main__":
    raise SystemExit(main())
