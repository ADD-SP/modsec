# Author paired evidence: exact AFTER 325abd217acb5386cf0676135acb89382be4d392

Measured by participating Designer agent-5395; author evidence, NOT independent verification. This report supersedes earlier AFTER conclusions only for the exact endpoint above; inherited raw measurements retain their own endpoint provenance.

## Result

**755/755 ordered phase snapshots match preserved unmodified installed ModSecurity v3.0.17.** All 19 invocations load and exit 0. Structural/known-answer assertions separately pass 3015/3015; these alone are not a compatibility judgment. Both exact public GET and POST examples match, as do every measured expanded fixture and observable control. The 40 retained metadata/logdata differences at prior aea4c9c80eadaf2c734ac8c106d96cc0af689d9a are absent on this endpoint. BEFORE at actual task fork b89c4ee1e33350d22af48f2ccbdb6458f06709fb matched 521/755; no native or BEFORE rerun was performed this turn.

The fixed local ordinary fruit inputs cover method plus named query/form targets, target order and presence, repeated values, mixed successful/missing values, capture on/off, occurrence/path witnesses, retained message metadata and ordered logdata, single retained message per rule, and phases 1–5/later readback. Scope is exactly the preserved 19 rule files and four TSV inputs; no whole-engine or unmeasured-scope compatibility claim. See REPORT.md and public provenance records for original input construction and public example assumptions.

## Execution and checks

Created a clean disposable shared source clone from /workspace, detached at requested 325abd217acb5386cf0676135acb89382be4d392; git-reported endpoint is after-325a-endpoint.txt. Compiled rust.rs through public API as a disposable example only. Primary product remained untouched (clean git status). Commands:

```sh
git clone --shared --no-checkout /workspace /tmp/t2283-after-src
git -C /tmp/t2283-after-src checkout --detach 325abd217acb5386cf0676135acb89382be4d392
sh /tmp/t2283-evidence/reproduce-rust-only.sh /tmp/t2283-after-src after-325a
```

Build: `cargo build --locked --manifest-path /tmp/t2283-after-src/Cargo.toml -p modsec --example t2283_paired`, default dev profile, PASS; log after-325a-build.log. Measurement execution: PASS, 19 invocations exit 0 (after-325a-runs.json). Comparison: 755 equal/755 (after-325a-summary.json; empty after-325a-differences.json). Assertions: 3015 pass/3015 (after-325a-assertions.json). Raw ordered outputs: raw/after-325a-*.out/.err. Normalized records: after-325a-normalized.json. Cargo tests, Clippy, formatting, coverage and Safety NOT RUN by Designer on this revision; author owns those checks. No dependency edits. Allowlisted current versions in after-325a-versions.txt, original reference/build configuration in versions.txt.

## Preserved input provenance and limitation

Scratch files did not survive the turn boundary. Restored previous source-only evidence artifact c43a51ff-64cb-45b1-86f4-0676b2c84abe, SHA256 b39beb8f256038cddeaf86859876cf166425ef61d078e556355d7dd9b602cc62. Verified all 23 input hashes equal original measured native inputs (after-325a-integrity.json). New Rust consumes those exact restored physical rule/TSV paths (after-325a-physical.json). Native and BEFORE reuse original measurements, not rebuilt/rerun. Original paired measurement used identical physical input files for both public clients. No cross-turn inode continuity or fresh simultaneous paired-run claim. All previous raw observations preserved unchanged.

## Reproduction and boundaries

Extract this combined source-only bundle under /tmp, creating /tmp/t2283-evidence. Build a disposable source checkout of exact endpoint and run reproduce-rust-only.sh as above with a new label. It recompiles Rust client from source and compares preserved native raw records. To reobserve both clients on shared physical inputs use reproduce.sh (not run this turn); see REPORT.md. Normalization decodes public message fields and retains order, rule ID and transaction/phase association; no field masking. No executables or Cargo target tree included. Earlier prototype records are historical author evidence, not this run or product changes.

Only isolated finite benign synthetic ordinary fruit pass/log inputs. No intervention calls, traffic, instrumentation, corpus/scenario execution, security research, credentials, full process environment or confidential data. No independent review/verification, safety, admission or acceptance claim.
