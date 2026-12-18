#!/usr/bin/env python3
"""Build source-only offline public clients and retain every raw observation."""
import os
import pathlib
import subprocess
import sys
from compare import blocks, compare, self_test

self_test()
here = pathlib.Path(__file__).resolve().parent
root = here.parents[3]
out = pathlib.Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=False)
inputs = blocks((here / "inputs.txt").read_text())
assert len(inputs) == 120
inputs.update(blocks((here / "boundaries.txt").read_text()))
assert len(inputs) == 132
commands = []


def run(args, **kw):
    commands.append(" ".join(map(str, args)))
    return subprocess.run(args, cwd=root, check=kw.pop("check", True), **kw)


with (out / "build.log").open("w") as log:
    flags = subprocess.check_output(
        ["pkg-config", "--cflags", "--libs", "modsecurity"], text=True
    ).split()
    run(["c++", "-std=c++17", "-Wall", "-Wextra", "-Werror",
         str(here / "native.cpp"), *flags, "-o", str(out / "native")],
        stdout=log, stderr=log)
    run(["cargo", "build", "-p", "modsec", "--example", "chain_member_context", "--locked"],
        stdout=log, stderr=log)
# Cargo's inherited target directory is obtained from metadata rather than changed.
import json
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=root, text=True
))
rust = pathlib.Path(metadata["target_directory"]) / "debug/examples/chain_member_context"
for mode in ["none", "observer"]:
    outputs = {side + ext: [] for side in ["native", "rust"] for ext in [".out", ".stderr"]}
    for name, source in inputs.items():
        config = out / (name + ".conf")
        config.write_text(source)
        for side, binary in [("native", out / "native"), ("rust", rust)]:
            record = run([str(binary), str(config), mode], capture_output=True)
            # Fixtures contain only ASCII ordinary labels, so decoding is lossless.
            outputs[side + ".out"].append("case|" + name + "\n" + record.stdout.decode("ascii"))
            outputs[side + ".stderr"].append("case|" + name + "\n" + record.stderr.decode("ascii"))
    for suffix, records in outputs.items():
        (out / (mode + "-" + suffix)).write_text("".join(records))
    result = compare("".join(outputs["native.out"]), "".join(outputs["rust.out"]))
    failed = [name for name, equal in result.items() if not all(equal)]
    with (out / "comparison.txt").open("a") as report:
        report.write(f"{mode}: {len(result)} configurations, {len(result)*8} transactions, differences={failed}\n")
    if failed:
        raise RuntimeError(f"{mode}: differences: {failed}")
# Explicit-empty declarations are rejected by both clients; transactions do not
# apply. Retain their exit status and unnormalized parser diagnostics separately.
with (out / "rejected-results.txt").open("w") as rejected:
    for name, source in blocks((here / "rejected.txt").read_text()).items():
        config = out / (name + ".conf")
        config.write_text(source)
        for side, binary in [("native", out / "native"), ("rust", rust)]:
            record = run([str(binary), str(config), "none"], capture_output=True, check=False)
            rejected.write(f"case|{name}|{side}|exit={record.returncode}\n")
            rejected.write(record.stdout.decode("ascii"))
            rejected.write(record.stderr.decode("ascii"))
            assert record.returncode != 0
            assert b"transaction|" not in record.stdout
with (out / "environment.txt").open("w") as env:
    for args in [
        ["git", "rev-parse", "HEAD"], ["rustc", "-vV"], ["cargo", "-V"],
        ["c++", "--version"], ["pkg-config", "--modversion", "--cflags", "--libs", "modsecurity"],
        ["sha256sum", "/opt/modsecurity-v3.0.17.tar.gz"], ["ldd", str(out / "native")],
    ]:
        run(args, stdout=env, stderr=env)
    for key in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_TARGET_DIR", "RUSTC_WRAPPER", "CC", "CXX"]:
        env.write(f"{key}={os.environ.get(key, '<unset>')}\n")
    for config in [root / ".cargo/config.toml", pathlib.Path.home() / ".cargo/config.toml"]:
        if config.exists():
            env.write(str(config) + "\n" + config.read_text() + "\n")
(out / "commands.txt").write_text("\n".join(commands) + "\n")
print((out / "comparison.txt").read_text(), end="")
