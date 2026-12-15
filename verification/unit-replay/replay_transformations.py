#!/usr/bin/env python3
"""Replay unchanged transformation inventory through the public byte API."""
import json
import subprocess
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

def upstream_json2bin(value):
    """Match upstream unit_test.cc json2bin after JSON string decoding."""
    def replace(match, width):
        digits = re.match(r"[0-9a-fA-F]+", match.group(1))
        if digits is None:
            return match.group(0)
        byte = int(digits.group(0)[:width], 16) & 0xff
        return chr(byte if byte < 0x80 else 0xdc00 + byte)
    value = re.sub(r"\\x([a-z0-9A-Z]{2})", lambda m: replace(m, 2), value)
    return re.sub(r"\\u([a-z0-9A-Z]{4})", lambda m: replace(m, 4), value)

def has_indeterminate(value):
    return any(re.match(r"[0-9a-fA-F]+", m.group(1)) is None
               for m in re.finditer(r"\\[xu]([a-z0-9A-Z]{2}|[a-z0-9A-Z]{4})", value))

def byte_string(value):
    return upstream_json2bin(value).encode("utf-8", "surrogateescape")
INVENTORY = ROOT / "verification/unit-inventory/cases.jsonl"
SUPPORTED = {"none", "lowercase", "utf8toUnicode", "trim", "compressWhitespace", "cmdLine", "removeWhitespace", "removeNulls", "urlDecode", "urlDecodeUni", "hexEncode", "sha1", "htmlEntityDecode", "jsDecode", "escapeSeqDecode", "cssDecode", "normalizePath", "normalizePathWin", "base64Decode", "base64DecodeExt", "length", "replaceComments", "removeComments", "removeCommentsChar", "parityEven7bit", "parityOdd7bit", "parityZero7bit"}

# Official fixtures retain their upstream names. Resolve only aliases whose
# implementations are already present; do not rewrite source metadata.
ALIASES = {"cmd_line": "cmdLine", "normalisePath": "normalizePath",
           "normalisePathWin": "normalizePathWin"}

def main():
    entries = [json.loads(line) for line in INVENTORY.read_text(encoding="utf-8").split("\n") if line]
    entries = [row for row in entries if row["category"] == "transformations"]
    output = []
    for row in entries:
        case = row["case"]
        name, value = case.get("name"), case.get("input")
        observation = error = None
        dispatch_name = ALIASES.get(name, name)
        if dispatch_name not in SUPPORTED:
            error = "unsupported_transformation"
        elif not isinstance(value, str):
            error = "invalid_fixture_input"
        elif has_indeterminate(value):
            error = "indeterminate_upstream_json2bin"
        else:
            request = f"transform-{dispatch_name}\t{byte_string(value).hex()}\n".encode()
            proc = subprocess.run(["cargo", "run", "--locked", "--quiet", "-p", "modsec-unit-replay"], cwd=ROOT, input=request, capture_output=True)
            raw = proc.stdout
            if proc.returncode or not raw.endswith(b"\n") or raw.count(b"\n") != 1:
                error = "adapter_process_or_framing_error"
            else:
                try:
                    observation = bytes.fromhex(raw[:-1].decode("ascii"))
                except (ValueError, UnicodeDecodeError):
                    error = "adapter_output_error"
        expected = case.get("output")
        expected_bytes = byte_string(expected) if isinstance(expected, str) and not has_indeterminate(expected) else None
        verdict = "not_asserted" if observation is None or expected_bytes is None else ("pass" if observation == expected_bytes else "fail")
        output.append({"id": f"transformations:{row['source']}#{row['ordinal']}", "source": row["source"], "ordinal": row["ordinal"], "case": case, "expected_output_hex": expected_bytes.hex() if expected_bytes is not None else None, "actual_output_hex": observation.hex() if observation is not None else None, "assertion": verdict, "adapter_error": error})
    path = ROOT / "verification/unit-replay/results/transformations.jsonl"
    path.write_text("".join(json.dumps(x, ensure_ascii=True) + "\n" for x in output), encoding="utf-8")
    from collections import Counter
    print(json.dumps({"total": len(output), **Counter(x["assertion"] for x in output), "unsupported": sum(x["adapter_error"] == "unsupported_transformation" for x in output), "result": str(path)}, sort_keys=True))

if __name__ == "__main__":
    main()
