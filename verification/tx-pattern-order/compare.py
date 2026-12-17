"""Compare only these ordinary public-client projections; not a general verifier."""
import pathlib
import re
import sys

root = pathlib.Path(__file__).parent
sections = pathlib.Path(sys.argv[1]).read_text().split("file=")[1:]
failed = 0
for section in sections:
    stem = pathlib.Path(section.splitlines()[0]).stem
    native = (root / (stem + ".native.out")).read_text()
    # The clients print the same benign quoted strings; Rust wraps optional fields.
    rust = re.sub(r'Some\(("(?:[^"\\]|\\.)*")\)', r'\1', section)
    statuses = (
        "load=accepted" in rust
        and " load=3 error=\"\"" in native
        and len(re.findall(r"^method=.*headers=Continue$", rust, re.M)) == 3
        and len(re.findall(r"^method=.*uri=1 headers=1 intervention=0 status=0 disruptive=0 messages=\d+$", native, re.M)) == 3
    )
    # Count/ordering of retained transaction messages and host callbacks are
    # independent channels. Tags are associated with the preceding message.
    channels = {}
    for label, pattern in (
        ("retained", r"^id=.*$"),
        ("host", r"^callback id=.*$"),
        ("tags", r"^tag=.*$"),
    ):
        channels[label] = re.findall(pattern, native, re.M) == re.findall(pattern, rust, re.M)
    passed = statuses and all(channels.values())
    failed += not passed
    print(stem, "PASS" if passed else "DIFF", "stages=", statuses, channels)
print("fixtures=", len(sections), "different=", failed)
sys.exit(bool(failed))
