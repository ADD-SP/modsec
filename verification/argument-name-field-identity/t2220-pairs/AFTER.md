# Combined author-support observations, T-2220

Participating Designer agent-5250; **not independent verification**. BEFORE actual task fork `cd21cd512eeef727eb708a4be38dfc74f6d7387b`; AFTER requested exact production/test checkpoint `b5fd7616dd459f812f452df8d2efb03c9b64df58`. Native baseline installed unmodified v3.0.17 public interfaces. See README.md for original BEFORE findings, provenance, original public example vs reconstructed reduction, normalization and scope limits.

## AFTER measured results

Locked source example build with `RUSTFLAGS=-D warnings` succeeded (exit 0). All three clients' Rust runs exited 0 with no stderr; source client's typed request-name assertions passed. This is a client run, not a test-suite, Clippy, fmt, coverage or independent acceptance result. No product files edited. Rule loading accepted; stage return observations retained raw. Ordered cumulative snapshot records:

| Fixture | Rust/native records | BEFORE differences | AFTER differences |
|---|---:|---:|---:|
| original1061 | 10/10 | 0 | 0 |
| reduced1063 (explicit reconstruction) | 10/10 | 10 | 0 |
| matrix | 155/155 | 63 | 34 |

All ordered IDs/snapshot associations equal; equal IDs alone do not establish behavior compatibility. Matrix final snapshot has 72 records each and 16 remaining differences (BEFORE 30). Of AFTER differences, 24 cumulative/12 final are bare equal-transform candidate association and subsequent TX witnesses, **within declared scope and not resolved**. Other 10 cumulative/4 final are previously recorded literal-selector controls. `comparison.json` retains every paired difference and `*.normalized.json` retains all paired semantic records, including agreements. `*.raw` retain ordered host/message/phase observations. Typed readback success is separate from incorrect rule message identity and TX effects.

For `equals-first-upper` query `KUMQUAT=one&Kumquat=two&kumquat=three`, Rust bare transformed message identity is `ARGS_GET_NAMES:KUMQUAT`, native `ARGS_GET_NAMES:kumquat`; reverse order gives Rust `kumquat`, native `KUMQUAT`. Both matched values are `kumquat`. POST SAPOTE/Sapote/sapote behaves analogously. Later TX:qn/fn witnesses in request and response phases preserve these differences. Native last matching candidate vs Rust first is an observation about retained public metadata, not internal processing. Ordinary positive and altered-label checks improve; original public working example remains unchanged. Do not present reduction-only agreement as full matrix parity.

## Reproduction and continuity

Primary source HEAD was asserted by `git rev-parse HEAD`; a clean `git archive` export made `/tmp/t2220-after`. Add only preserved client.rs as `crates/modsec/examples/t2220pairs.rs`; then:

```
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2220-target cargo build --manifest-path /tmp/t2220-after/Cargo.toml --locked -p modsec --example t2220pairs
# For x=original1061 reduced1063 matrix:
/tmp/t2220-target/debug/examples/t2220pairs /tmp/t2220-pairs/$x.conf /tmp/t2220-pairs/$x.tsv
python3 /tmp/t2220-pairs/compare.py
```

Use `reproduce.sh CLEAN_DISPOSABLE_CHECKOUT EXACT_SHA after` for a new reproduction. That script recompiles both source clients; it reuses stored native raw measurements when present. Remove native raw files only if intentionally conducting a new native run, retaining old evidence separately. Actual AFTER reused valid original native measurement and did not rerun BEFORE/native for packaging. Installed native library hash and pkg-config version still exactly match BEFORE records. AFTER Cargo.lock hash matches BEFORE. Scoped versions recorded separately in after-environment.txt.

**Continuity limitation:** original /tmp physical files were absent after the agent workspace restarted. Restored exact prior source-only archive bytes (verified artifact archive SHA256, all eight client/input SHA256 entries), without setup.py or regeneration. Shared restored physical rules/inputs were used by AFTER client; original runs used the same byte files before restart. Inode continuity across turns cannot be claimed. See after-source-origin.txt. Both endpoints remain reproducible; no measurement was repeated just for packaging.

Archive is source/evidence only, screened for fixed ordinary synthetic labels, allowlisted versions/build paths and native nondeterministic transaction IDs. No binaries, full environment, credentials, traffic, instrumentation, interventions, corpus/scenario/security tests or product modifications. Finite local pass/log scope only; no broad compatibility or Safety claim. Author notified that equal-transform association remains unresolved at this checkpoint.
