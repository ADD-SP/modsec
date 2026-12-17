# Requested exact checkpoint AFTER10

Participating author-side Designer evidence by agent-5112, NOT independent verification. Measured Rust endpoint: `1b69f6f84dd369774c91ef02e7fc201255debd53`, verified in clean disposable source clone. Actual task fork BEFORE remains `d0e1cfae0696ec72e3d2fa467a9e14558c858eac`. Original installed unmodified public v3.0.17 Native and actual-fork BEFORE measurements are preserved and reused, NOT rerun. Earlier reports retain their original endpoints.

## Results

Locked dev-profile public-client build succeeded (exit 0). Four configurations accepted; twenty transactions completed request/response/logging with Ok(Continue). Public messages, errors and phase returns are retained in raw/rust-after10-*.txt. Whole normalized Serial equality: ABZ 5/5, AFZ 4/5, ABFZ 4/5, AZ 5/5. Thus 18/20 rows match; five AZ rows are framing controls, not B/F coverage. Two missing-response-facts rows retain typed MissingSectionFacts(F) in both serializers while Native emits bytes: bounded unsupported outcomes, NOT passes. All 18 emitted Serial files and all 18 emitted text files are byte-identical to AFTER9. ABZ includes the measured additional LF before Z. Text is a separate public contract and is not asserted equal to Native Serial. Full ordered normalized observations: after10-comparison.json. Raw bytes: raw/after10-*.

Only timestamps and record boundaries are normalized by the preserved compare.py. Header values/order, start lines, identity, and whitespace remain observable. Inputs cover ordered repeats, attached-empty and missing headers, altered labels/method/URI/protocol/status, and fresh control. No conclusion beyond these finite ordinary synthetic fruit pass/log examples.

## Commands executed

```sh
cd /tmp/t2157-paired
git clone --quiet --no-hardlinks /workspace after10-src
git -C after10-src checkout --quiet --detach 1b69f6f84dd369774c91ef02e7fc201255debd53
{ git -C after10-src rev-parse HEAD; git -C after10-src status --porcelain; rustc --version; cargo --version; pkg-config --modversion modsecurity; sha256sum inputs/* rust.rs native.cpp; } >after10-environment.txt
mkdir -p after10-src/crates/modsec/examples
cp rust.rs after10-src/crates/modsec/examples/paired_headers.rs
CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example paired_headers --manifest-path after10-src/Cargo.toml >raw/rust-after10-build.log 2>&1
for parts in ABZ AFZ ABFZ AZ; do
 mkdir -p raw/after10-$parts
 /workspace/target/debug/examples/paired_headers inputs/$parts.conf inputs/transactions.tsv raw/after10-$parts >raw/rust-after10-$parts.txt 2>&1
done
python3 compare.py after10
git -C after10-src diff --stat # empty tracked diff
git -C /workspace status --porcelain # empty
```

Comparison output: 20 records, 18 whole Serial equal, 18 selected payload equal (includes five vacuous AZ controls). Byte comparison of all 36 emitted files against AFTER9: 36 identical. No test, Clippy, formatting, safety or independent approval claims. Primary product untouched. No instrumentation, intervention calls, traffic, corpus or security research.

## Preservation

The prior archive 05588219-e078-4775-a9c4-77253d09f8b9 was restored byte-identically (SHA256 099f67c55672368a87dca78ce89cbed0cc2ec01dd33c17c27f6133096ff38fcb). /tmp had reset, so original physical inode continuity across turns cannot be claimed. Original paired measurements used shared physical inputs; this AFTER uses restored identical bytes unchanged. Archive includes source clients, shared inputs, original commands and observations plus this increment, excluding executables, build directories and source clones. Public PR #1054 discussion read fully (three items, next_offset null); this measures current observable behavior, not permanent-test sufficiency. Restore archive under /tmp/t2157-paired and follow commands above; original Native/BEFORE reproduction is in REPORT.md and reproduce.sh. Preserve endpoint provenance when importing evidence into Git.

This request supersedes the mistaken checkpoint in AFTER9; earlier measurements retain their endpoints. This is the requested public-interface observable comparison, not a review decision about permanent tests. All emitted output equality against AFTER9 was asserted in Python before packaging.
