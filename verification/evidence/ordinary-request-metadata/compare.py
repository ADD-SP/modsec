"""Compare only synthetic rule IDs, message bytes and data bytes."""
from pathlib import Path
import sys

def records(path):
    return [line for line in Path(path).read_text().splitlines()
            if line[:1].isdigit()]

left, right = map(records, sys.argv[1:])
print(f"retained observations: native={len(left)}, Rust={len(right)}")
print(f"equal={left == right}")
sys.exit(0 if left == right and left else 1)
