# T2122 paired author measurement

Participating Designer: **author evidence, not independent verification**. This report supersedes REPORT.md's pending-AFTER statement, retaining its public provenance, reconstruction disclosure, projection and coverage limitations.

## Endpoints and file continuity

Actual task fork / BEFORE: `2fc5c691b0d437336dee5658642154927083d941`.
Requested production checkpoint / AFTER: `80d0f8622fdb2d78227f2e807cc5ccb459e0c41a`.
Both source-built in separate disposable local clones from /workspace; exact endpoints printed in exact-paired-versions.txt. Product checkout untouched. Only client example added to disposable clones, not production. No instrumentation or intervention calls.

The previous turn's /tmp files did **not** survive. Copied the exact committed source evidence at this requested checkpoint from `verification/gaps/ARGS-QUERY-NAME-PATTERN-001/evidence/` to `/tmp/t2122-evidence`, without running prepare.py or extend.py. No fixture was regenerated or edited. Rebuilt native, baseline Rust and requested-head Rust clients from source, then reran BEFORE and AFTER on these SAME copied physical fixture paths and inputs.json. `restored-before/physical-files.json` equals `after/physical-files.json` including inode/device/hash. Historical cross-turn inode continuity is NOT claimed. Historical BEFORE and previous AFTER records remain under before/, previous-restored-before/ and previous-after-1f7f136/. The prior report is PREVIOUS-PAIRED-REPORT-1f7f136.md; it is historical, NOT current-head evidence. Current outputs are under restored-before/ and after/, with exact-* build/version/summary/verification records. Both current endpoints were actually executed this turn; the requested head result is not inferred from the older head.

All historical BEFORE normalized observations and statuses reproduced exactly; all new native observations remained stable across the new BEFORE and AFTER runs. Requested-head normalized observations and statuses also equal those of the previously measured 1f7f136 checkpoint, checked separately in exact-previous-after-stability.txt. Only semantic streams are compared across turns, not file identities. inputs.json identity/hash recorded after both executions in exact-input-identity.json; it was never rewritten during the measurements.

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

Source build commands: native and BOTH Rust builds passed independently, logs exact-native-build.log, exact-before-build.log, exact-after-build.log. Dependency lock unchanged (exact-paired-versions.txt). Public installed unmodified v3.0.17 runtime/version confirmed in each native stdout and pkg-config output. Original archive hash matches mission. No archived binaries included or used; native source rebuilt this turn.

```sh
# Restore source archive to /tmp, then use existing physical inputs; do not regenerate.
for label in before after; do
  git clone --shared --no-checkout /workspace /tmp/t2122-$label
 done
git -C /tmp/t2122-before checkout --detach 2fc5c691b0d437336dee5658642154927083d941
git -C /tmp/t2122-after checkout --detach 80d0f8622fdb2d78227f2e807cc5ccb459e0c41a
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

## Exact-checkpoint update

This report records fresh measurements for the concrete author request at `80d0f8622fdb2d78227f2e807cc5ccb459e0c41a`, not the older production head. Source-only archive contains no compiled clients or Cargo target trees. Reproduction uses the copied files directly; do not run fixture generators. To preserve physical files within a reproduction, run both endpoints before cleanup or turn teardown. Artifact byte restoration preserves content but cannot preserve prior device/inode identity. Primary /workspace remains unchanged; evidence publication/commit is delegated to the assigned Engineer (this Designer has no checkpoint tool). The new executions are bounded fruit pass/log measurements, not independent acceptance, product regression tests or a comprehensive compatibility claim.
