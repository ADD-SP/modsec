#!/usr/bin/env python3
from pathlib import Path
import sys

evidence = Path(__file__).parent
output = Path(sys.argv[1])
configs = sorted(evidence.glob("*.conf")) + sorted((evidence / "variants").glob("*.conf"))
for config in configs:
    name = config.stem
    native = evidence / f"{name}.native.raw"
    rust = output / f"{name}.rust.raw"

    def messages(path):
        return [
            tuple(line.split("\t")[1:])
            for line in path.read_text().splitlines()
            if line.startswith("MESSAGE\t")
        ]

    left, right = messages(native), messages(rust)
    if left != right:
        raise SystemExit(f"{name}: mismatch native={len(left)} Rust={len(right)}")
    print(f"{name}: identical ordered MESSAGE rows ({len(left)})")
