# T2122 paired author measurement

Participating Designer: **author evidence, not independent verification**. This report supersedes REPORT.md's pending-AFTER statement, retaining its public provenance, reconstruction disclosure, projection and coverage limitations.

## Endpoints and file continuity

Actual task fork / BEFORE: `2fc5c691b0d437336dee5658642154927083d941`.
Requested production checkpoint / AFTER: `1f7f13661c2796d568723e31654097d594978c88`.
Both source-built in separate disposable local clones from /workspace; exact endpoints printed in paired-versions.txt. Product checkout untouched. Only client example added to disposable clones, not production. No instrumentation or intervention calls.

Original /tmp physical files did **not** survive the turn boundary. Restored the exact source archive `8ca79a3a-8f73-4999-9706-3afab8e7c140` (sha256 aef52e8286f830bacc0f29543f3eeebfecee457a7da2cdedee61243511268807). Did not execute prepare.py or extend.py. To recover a genuine physical paired comparison, rebuilt BEFORE too and reran both engines BEFORE then AFTER on these same restored physical rule paths and inputs.json. `restored-before/physical-files.json` equals `after/physical-files.json` including inode/device/hash. Historical pre-boundary inode continuity is NOT claimed. All historical BEFORE normalized observations and statuses reproduced exactly; native observations also unchanged across both new runs. Original raw historical records retained under before/; new paired records under restored-before/ and after/.

## Measured results

28 configurations × 3 fresh transactions per engine at each endpoint. All 112 executions exited zero; all loads accepted. BEFORE 17/28 ordered projections agree, AFTER 24/28. BEFORE Rust108/native168 message records; AFTER Rust153/native168. These are observed compatibility assertions, not product test-suite pass counts.

* Actual public basket_ pattern chain: BEFORE0/6 Rust/native, AFTER6/6. Transaction0/2 show chain211530, immediate211531 and body211532 with `|||TX:query_seen|NECTARINE`; transaction1 none. Literal6/6 and pattern/literal miss0/0 unchanged.
* Simple pattern variant: BEFORE0/9, AFTER9/9; actual immediate/body TX readbacks are MANGO, distinct from chain NECTARINE. Literal simple9/9 unchanged.
* Renamed orchard/PAPAYA, suffix, anchored exact-name pattern, reverse order and equal repeated-name positives now agree6/6. Missing/literal/count-literal controls remain equal.
* Public #1023 named repeated candidate effects and reconstructed #1033 negative repeated controls continue matching. No claim of original negative archived byte identity (see REPORT.md).

### Remaining observable differences — not resolved by this checkpoint

Three candidate-dependent pattern variants remain6/9 Rust/native. For forward MANGO/PLUM input, AFTER Rust immediate/body logdata is `1|0|seed-MANGO||PLUM`; native `2|1|seed-MANGO-PLUM|PLUM|PLUM` plus chain211541. Reverse input Rust `1|0|seed-PLUM||MANGO`; native `2|1|seed-PLUM-MANGO|MANGO|MANGO` plus chain. Mixed repeated-name pattern has the forward difference. Thus selector activation improved, but later candidate actions/child/TX effects are not fully equivalent. This is an observation, not a claim about internal cause or required fix design.

Pattern count `&ARGS_GET:/^basket_/ @eq 2` remains0/6; absent pattern count0/0 and literal count6/6 agree. Keep this difference explicitly open or scope it separately; do not advertise all pattern-query behavior as solved.

## Commands / separate ledger

Source build commands: native and BOTH Rust builds passed independently, logs after-native-build.log, restored-before-build.log, after-build.log. Dependency lock unchanged (paired-versions.txt). Public installed unmodified v3.0.17 runtime/version confirmed in each native stdout and pkg-config output. Original archive hash matches mission. No archived binaries included or used; native source rebuilt this turn.

```sh
# Restore source archive to /tmp, then use existing physical inputs; do not regenerate.
for label in before after; do
  git clone --shared --no-checkout /workspace /tmp/t2122-$label
 done
git -C /tmp/t2122-before checkout --detach 2fc5c691b0d437336dee5658642154927083d941
git -C /tmp/t2122-after checkout --detach 1f7f13661c2796d568723e31654097d594978c88
for label in before after; do
 cp /tmp/t2122-evidence/client.rs /tmp/t2122-$label/crates/modsec/examples/t2122_pair.rs
 cargo build --locked -p modsec --example t2122_pair --manifest-path /tmp/t2122-$label/Cargo.toml
 done
c++ -std=c++17 /tmp/t2122-evidence/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2122-native
python3 /tmp/t2122-evidence/run.py restored-before /tmp/t2122-before/target/debug/examples/t2122_pair /tmp/t2122-native
python3 /tmp/t2122-evidence/run.py after /tmp/t2122-after/target/debug/examples/t2122_pair /tmp/t2122-native
python3 /tmp/t2122-evidence/verify_pair.py
```

Paired assertion check passed for replay/stability/file identities/statuses, while compatibility24/28 as above. Product regression tests, Clippy, rustfmt and production -Dwarnings builds **not run** for this measurement; none implied by source-client builds. Allowlisted versions/build commands/paths/lock hashes only, no environment dump. Full raw stdout/stderr and ordered OBS normalization preserved, no sorting. No traffic, corpus, scenarios, security research, real policies or instrumentation. Scope is finite benign ordinary synthetic fruit pass/log behavior through public message interfaces. No comprehensive compatibility claim.
