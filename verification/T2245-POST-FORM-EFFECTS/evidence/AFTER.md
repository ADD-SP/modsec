# T-2245 paired BEFORE/AFTER author evidence
Participating Designer agent-5313 personally measured both endpoints. Not independent evidence.
BEFORE actual task workspace.base: abf35202bc2eca5561250d2e1a66e056caae4e34.
AFTER requested production checkpoint: 5191e574fd751299bafa05143237539e90883fbf.
Disposable local source clone was detached at the exact AFTER SHA, compiled from source.
No product source edits, instrumentation, intervention calls, traffic or security tests.

## Preservation disclosure
Original /tmp physical files were absent after workspace turnover. Restored the exact BEFORE
source archive artifact 5d1e7daf-7eaf-459d-8f7e-032223df5734, SHA256
9bda7c1987dccd230e23ba0ff642d5d8444422d30c7870418acce121ca67788f.
Did not regenerate rules or TSV. compare.py confirms every restored conf and TSV SHA256 matches
BEFORE identities. AFTER native and Rust read the same restored physical files; run.py asserts
inode/device/hash unchanged across each pair. Original across-turn inode preservation cannot
be claimed. This is a preservation limitation, not byte-equivalence uncertainty.

## Actual findings
Both builds succeed. All 6 configurations and 66 transactions per engine execute with exit 0.
Native normalized ordered observations are byte-identical BEFORE/AFTER in all configurations.
Rust AFTER still differs in all 4 POST streams, transactions 0,1,3,10 (differing/reversed positives,
no-empty positive pair, repeated fresh original). The 2 GET controls agree in full.
Public capture tx0 native:
seed-GUAVA-APRICOT|APRICOT|APRICOT|3|ARGS_POST:regex(^crate_)
Rust BEFORE: seed-APRICOT-APRICOT|APRICOT|APRICOT|3|ARGS_POST:regex(^crate_)
Rust AFTER: seed-GUAVA-GUAVA|GUAVA|GUAVA|3|ARGS_POST:regex(^crate_)
Public ordinary tx0 native 2|seed-GUAVA-APRICOT|, Rust BEFORE/AFTER 2|seed-APRICOT-GUAVA|.
Renamed PLUM/LYCHEE fixtures expose equivalent differences, persisting at logging.
Equal duplicates, single successes, misses, explicit empty, absent and empty body agree;
retained message counts/order remain equal even when state-witness payload differs.
Single retained candidate-rule message is not evidence that each success effect agrees.
No compatibility success claim for this checkpoint. Equality assertions false are behavior
findings, distinct from successful process exits and rule loads. Detailed raw, normalized and
diff records are under before/ and after/; comparison.json reports predicate outcomes.

## Reproduce AFTER
Use original fixture files in this archive, never fixtures.py to regenerate them.
From /tmp/t2245-pair (clone source repository with exact commit available):
git clone --shared --no-checkout /workspace after
git -C after checkout --detach 5191e574fd751299bafa05143237539e90883fbf
cp evidence/client.rs after/crates/modsec/examples/t2245_pair.rs
cargo build --locked -p modsec --example t2245_pair --manifest-path after/Cargo.toml
mkdir -p bin
c++ -std=c++17 evidence/native.cpp -o bin/native $(pkg-config --cflags --libs modsecurity)
python evidence/run.py after /tmp/t2245-pair/after/target/debug/examples/t2245_pair
python evidence/compare.py
Recorded exact runtime argv: after/commands.jsonl. Build logs and allowlisted environment:
after-build.log, native-after-build.log, after-versions.txt. Native public runtime version
is in raw stdout; installed library/tarball SHA256 and Cargo.lock match BEFORE.
Public #1068 source comment body retained in public-7799549577.txt; earlier BEFORE read
all 9 discussion entries to exhaustion. No need to repeat the public-source measurement.

## Check ledger / limits
AFTER cargo build --locked -p modsec --example t2245_pair: PASS (not -D warnings claim).
AFTER c++ public client via pkg-config: PASS. Paired runner: completed all six configs.
Fixture hash and native normalized stability comparison: PASS.
Behavior equality: FAIL for four POST configs, PASS for two GET configs, bounded inputs only.
No unit/integration suite, Clippy, formatting, coverage, dependency admission or Safety work.
Normalization and observable boundaries remain as documented in README.md. No host state
readback, internal order assertion, chain/multiMatch/mixed-method or general correctness claim.
