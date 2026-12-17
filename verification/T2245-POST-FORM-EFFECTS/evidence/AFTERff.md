# T-2245 exact production checkpoint paired AFTER
Participating Designer author evidence, NOT independent review or verification.
Measured Rust ffcc9f3b2ddd84c1b9ae3671e0ce60998495c7f3 in a clean disposable
local source clone; product /workspace untouched. Added only the preserved public
client to the disposable clone. Installed unmodified v3.0.17 reference client rebuilt
from preserved native.cpp with pkg-config; no archived executable used.

## Results
All six preserved fruit configurations accepted, eleven fresh transactions per
configuration per engine (66 each). All processes exited 0. All six full ordered OBS
streams agree (53,71,22,40,53,71 rows). compare_ff.py assertions PASS: identical
input hashes to original BEFORE, stable native BEFORE/AFTER observations, equal
current streams and zero process exit codes. Process success is separate from
behavior equality. Raw public stage returns and message records remain in afterff/.

Original public capture tx0 now agrees:
seed-GUAVA-APRICOT|APRICOT|APRICOT|3|ARGS_POST:regex(^crate_)
Tx1 reversed values agrees: seed-APRICOT-GUAVA|GUAVA|GUAVA|3|ARGS_POST:regex(^crate_).
Earlier Rust repeated-capture residual no longer observed. Ordinary POST and GET
controls also agree, including renamed fruit fixtures, repeated positives, empty,
absent, miss, duplicate and fresh-transaction controls. No residual found in these
preserved inputs; this does not prove general compatibility. No new inputs generated.

## Physical input provenance
Turn turnover removed earlier /tmp. Restored source-only archive
3a5e294e-5fb2-445e-a15c-5aec3138c09e byte-for-byte, without running fixtures.py.
Across-turn inode continuity cannot be claimed. Both rebuilt clients read the SAME
restored physical files, whose device/inode/hash were checked unchanged across
each current pair. comparisonff.json proves hashes match original BEFORE.
See original README.md for normalization, observation boundaries and BEFORE
endpoint abf35202bc2eca5561250d2e1a66e056caae4e34; prior reports retain their own
endpoint provenance and are not presented as current-head evidence.

## Reproduction
Restore combined source-only archive at /tmp/t2245-pair. Do not regenerate fixtures.
git clone --shared --no-checkout /workspace /tmp/t2245-pair/checkff
git -C /tmp/t2245-pair/checkff checkout --detach ffcc9f3b2ddd84c1b9ae3671e0ce60998495c7f3
cp /tmp/t2245-pair/evidence/client.rs /tmp/t2245-pair/checkff/crates/modsec/examples/t2245_pair.rs
cargo build --locked -p modsec --example t2245_pair --manifest-path /tmp/t2245-pair/checkff/Cargo.toml
mkdir -p /tmp/t2245-pair/bin
c++ -std=c++17 /tmp/t2245-pair/evidence/native.cpp -o /tmp/t2245-pair/bin/native $(pkg-config --cflags --libs modsecurity)
python /tmp/t2245-pair/evidence/run.py afterff /tmp/t2245-pair/checkff/target/debug/examples/t2245_pair
python /tmp/t2245-pair/evidence/compare_ff.py
Runner appends command logs; remove only afterff/ when intentionally reproducing.

## Check ledger and limits
Rust locked source build PASS; C++ source client build PASS; paired executions and
comparison assertions PASS. No -D warnings claim. Tests, Clippy, formatting,
coverage, dependency admission and Safety not run or claimed. versionsff.txt is
restricted to compiler/library versions, exact endpoint, disposable checkout status,
source/lock/library checksums. No full environment collected.
No instrumentation, interventions, traffic, security work or host state access.
Only finite fixed ordinary synthetic fruit pass/log public-interface observations.
