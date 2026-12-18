"""Bounded local ordinary-body probe. Raw observations, not a CRS acceptance tool."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

TAIL = "SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecRequestBodyLimit 13107200\nSecRequestBodyNoFilesLimit 131072\n"
CONTROLS = {
    "baseline": "",
    "access-off": "SecResponseBodyAccess Off\n",
    "access-final-on": "SecResponseBodyAccess Off\nSecResponseBodyAccess On\n",
    "limit-partial": "SecResponseBodyLimit 8\n",
    "limit-final": "SecResponseBodyLimit 8\nSecResponseBodyLimit 12\n",
    "mime-add-json": "SecResponseBodyMimeType application/json\n",
    "mime-clear": "SecResponseBodyMimeTypesClear\n",
    "mime-clear-add": "SecResponseBodyMimeTypesClear\nSecResponseBodyMimeType text/plain\n",
    "response-reject": "SecResponseBodyLimit 8\nSecResponseBodyLimitAction Reject\n",
    "action-final-partial": "SecResponseBodyLimit 8\nSecResponseBodyLimitAction Reject\nSecResponseBodyLimitAction ProcessPartial\n",
}
SMALL = "plain\ttext/plain\t10\nhtml\ttext/html\t11\nxml\ttext/xml\t19\njson\tapplication/json\t16\nmissing\t-\t10\nempty\ttext/plain\t0\nparameter\ttext/plain; charset=utf-8\t10\neight\ttext/plain\t8\nnine\ttext/plain\t9\nfresh\ttext/plain\t10\n"
LARGE = "boundary\ttext/plain\t524288\npartial\ttext/plain\t524289\n"

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def parse(raw, names):
    """Reject incomplete/duplicate/malformed streams before comparison."""
    rows = {}
    for line in raw.decode("ascii").splitlines():
        parts = line.split("\t")
        kind = parts[0]
        if kind == "CONFIG":
            if len(parts) != 3 or parts[1] not in ("true", "false") or not parts[2].isdigit():
                raise ValueError("invalid CONFIG")
            key = (kind,)
        elif kind == "SUBMIT":
            if len(parts) != 4 or not all(v.isdigit() for v in parts[2:]):
                raise ValueError("invalid SUBMIT")
            key = (kind, parts[1])
        elif kind == "PHASE":
            if len(parts) != 7 or any(v not in ("true", "false") for v in parts[2:]):
                raise ValueError("invalid PHASE")
            key = (kind, parts[1])
        elif kind == "VALUE":
            if len(parts) != 4 or parts[2] not in ("RESPONSE_BODY", "TX:outbound_anomaly_score"):
                raise ValueError("invalid VALUE")
            if parts[3] != "-":
                bytes.fromhex(parts[3])
            key = tuple(parts[:3])
        elif kind == "MESSAGE":
            # Preserve order/multiplicity separately; no raw message text normalization.
            if len(parts) != 3 or parts[1] not in names or not parts[2].isdigit():
                raise ValueError("invalid MESSAGE")
            key = (kind, parts[1], sum(k[0] == kind and k[1] == parts[1] for k in rows))
        else:
            raise ValueError("unknown record")
        if key in rows or (kind != "CONFIG" and parts[1] not in names):
            raise ValueError("duplicate or unknown transaction")
        rows[key] = parts[1:]
    required = {("CONFIG",)}
    for name in names:
        required.update({("SUBMIT", name), ("PHASE", name), ("VALUE", name, "RESPONSE_BODY"), ("VALUE", name, "TX:outbound_anomaly_score")})
    if not required.issubset(rows):
        raise ValueError("incomplete stream")
    return rows

def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--large", action="store_true", help="Also submit recommended-limit boundary bodies")
    parser.add_argument("--rust", type=Path, required=True)
    parser.add_argument("--native", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir()  # Never overwrite previous evidence.
    crs = Path("/opt/owasp-crs-4.31.0")
    sources = [Path("/opt/modsecurity-3.0.17/modsecurity.conf-recommended"), crs / "crs-setup.conf.example", *sorted((crs / "rules").glob("*.conf"))]
    if len(sources) != 29:
        raise ValueError("expected complete 27-rule-file graph")
    auxiliary = [Path("/opt/modsecurity-3.0.17/unicode.mapping"), *sorted((crs / "rules").glob("*.data"))]
    before = {str(p): digest(p) for p in sources + auxiliary}
    (args.output / "sources.json").write_text(json.dumps(before, indent=2) + "\n")
    metadata = {"revision": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
                "rust_binary_sha256": digest(args.rust), "native_binary_sha256": digest(args.native),
                "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
                "modsecurity_pkg_config": subprocess.check_output(["pkg-config", "--modversion", "modsecurity"], text=True).strip(),
                "large": args.large, "scope": "ordinary local response bodies; no acceptance verdict"}
    (args.output / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
    base = "".join(f"Include {p}\n" for p in sources) + TAIL
    summary = {}
    for control, tail in CONTROLS.items():
        directory = args.output / control
        directory.mkdir()
        profile = directory / "profile.conf"
        profile.write_text(base + tail)
        fixture = SMALL + (LARGE if control == "baseline" and args.large else "")
        (directory / "input.tsv").write_text(fixture)
        names = [line.split("\t")[0] for line in fixture.splitlines()]
        observed = {}
        for side in ("native", "rust"):
            command = [str(getattr(args, side).resolve()), str(profile.resolve())]
            result = subprocess.run(command, input=fixture.encode(), capture_output=True, timeout=240)
            (directory / f"{side}.stdout").write_bytes(result.stdout)
            (directory / f"{side}.stderr").write_bytes(result.stderr)
            if result.returncode:
                raise RuntimeError(f"{side}/{control} failed: {result.returncode}")
            observed[side] = parse(result.stdout, names)
        keys = observed["native"].keys() | observed["rust"].keys()
        differences = []
        for key in sorted(keys):
            n, r = observed["native"].get(key), observed["rust"].get(key)
            if n != r:
                differences.append({"key": key, "native": n, "rust": r})
        summary[control] = {"transactions": len(names), "differences": differences}
    if before != {str(p): digest(p) for p in sources + auxiliary}:
        raise RuntimeError("upstream fixture changed")
    (args.output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({k: len(v["differences"]) for k, v in summary.items()}))

if __name__ == "__main__":
    main()
