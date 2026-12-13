#!/usr/bin/env python3
"""Record provenance for the local ModSecurity v3.0.17 reference environment."""
import argparse
import hashlib
import json
import os
import pathlib
import platform
import subprocess
import sys

EXPECTED_ARCHIVE_SHA256 = "f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50"
OPTIONAL = ("libxml-2.0", "lua5.4", "pcre2-8", "yajl", "libcurl", "libmaxminddb", "libfuzzy")


def command(argv):
    try:
        p = subprocess.run(argv, capture_output=True, text=True, check=False)
        return {"argv": argv, "returncode": p.returncode, "stdout": p.stdout, "stderr": p.stderr}
    except OSError as e:
        return {"argv": argv, "error": str(e)}


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def runtime_probe():
    flags = command(["pkg-config", "--cflags", "--libs", "modsecurity"])
    if flags.get("returncode") != 0:
        return {"error": "pkg-config flags unavailable", "details": flags}
    import shlex
    import tempfile
    with tempfile.TemporaryDirectory(prefix="modsec-version-probe-") as td:
        exe = str(pathlib.Path(td) / "probe")
        source = '#include <modsecurity/modsecurity.h>\n#include <iostream>\nint main(){ modsecurity::ModSecurity m; std::cout << m.whoAmI() << "\\n"; }\n'
        compile_result = subprocess.run(["c++", "-x", "c++", "-", "-o", exe, *shlex.split(flags["stdout"])],
                                       input=source, text=True, capture_output=True, check=False)
        if compile_result.returncode:
            return {"compile_returncode": compile_result.returncode, "stdout": compile_result.stdout, "stderr": compile_result.stderr}
        return command([exe])

def record():
    archive = pathlib.Path("/opt/modsecurity-v3.0.17.tar.gz")
    source = pathlib.Path("/opt/modsecurity-3.0.17")
    pc = command(["pkg-config", "--modversion", "modsecurity"])
    deps = {name: command(["pkg-config", "--modversion", name]) for name in OPTIONAL}
    # Query the loaded library through its public runtime interface, not the
    # header macro alone. Build only a temporary local probe.
    runner = runtime_probe()
    # Source digest is a deterministic digest of eligible filesystem-tree paths and bytes,
    # excluding generated build outputs. This supplements, not replaces, archive hash.
    source_hash = hashlib.sha256()
    if source.is_dir():
        for p in sorted(x for x in source.rglob("*") if x.is_file() and not any(part in {".git", ".deps", ".libs"} for part in x.parts) and "/build/" not in str(x)):
            rel = p.relative_to(source).as_posix().encode()
            source_hash.update(len(rel).to_bytes(8, "big")); source_hash.update(rel)
            source_hash.update(bytes.fromhex(sha256(p)))
    archive_hash = sha256(archive) if archive.is_file() else None
    return {
        "schema": "modsec-reference-environment-v1", "runtime": {"python": sys.version, "platform": platform.platform()},
        "reference": {"version_expected": "3.0.17", "pkg_config": pc, "runtime_probe": runner,
                      "source_directory": str(source), "source_digest_sha256": source_hash.hexdigest() if source.is_dir() else None,
                      "source_archive": str(archive), "source_archive_sha256": archive_hash,
                      "source_archive_sha256_expected": EXPECTED_ARCHIVE_SHA256,
                      "archive_hash_matches_expected": archive_hash == EXPECTED_ARCHIVE_SHA256},
        "optional_components": deps,
        "environment": {k: os.environ[k] for k in sorted(os.environ) if k in ("PATH", "LD_LIBRARY_PATH", "PKG_CONFIG_PATH", "MODSEC_RULES_CHECK")},
        "warning": "A runtime/tool probe is recorded as raw evidence; this report does not assert compatibility or reference test success."
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("-o", "--output", help="write JSON report to this path (default stdout)")
    args = ap.parse_args()
    rendered = json.dumps(record(), indent=2, sort_keys=True) + "\n"
    if args.output:
        pathlib.Path(args.output).write_text(rendered, encoding="utf-8")
    else:
        sys.stdout.write(rendered)

if __name__ == "__main__":
    main()
