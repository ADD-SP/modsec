# T-2268 replay AFTER evidence

Participating Designer agent-5360 author-side measurements, NOT independent evidence or approval. Supersedes corrected AFTER conclusions only at the new endpoint; all prior evidence retained.

## Provenance and reproduction

Actual source endpoint measured: e5c4659f71a4770fdb77e3f8e7f16f1484a5d70d. Actual task workspace.base remains 08a954ffffbca112b11b8f9a093376cbdf48d0c5. Clean disposable local source checkout from authorized /workspace, detached at requested exact commit; only source client example added to disposable checkout. Primary product untouched (git status clean). No instrumentation or production edits.

Restored prior source-only evidence archive 9da60b5a-8885-4bca-a463-1844253b0555, SHA256 f3ddf235ea92d8b8de1ca40244eca9cd636ef26b055dca28fdadb31e59141b0a. Historical physical files unavailable after workspace reset; continuity NOT claimed. Preserved fixture bytes/lengths checked against original measurement records, with before/after inode and hash checks around each new Rust consumer. No regenerated fixtures. Original native observations reused explicitly, NOT rerun; each native stdout/stderr byte-identical to original BEFORE. Public interface clients retained. Prior reports document original public examples, native v3.0.17 version verification and baseline results.

Reproduce: extract evidence alongside disposable source checkout as /tmp/t2268-pair/{evidence,source}; checkout exact endpoint; run `sh evidence/reproduce-after-replay.sh`. This builds client source, executes Rust only, compares original native records. For original paired replay use reproduce.sh at actual base per REPORT.md. Do not run prepare.py between stages. Source-only archive excludes binaries, targets and Git databases.

## Actual results

12 configurations,177 transactions. All load/return/method/URI/final witness checks passed. Native expected count/hit assertions354/354 passed; comparison script success is NOT an assertion of compatibility.

| Observable | BEFORE | First AFTER | Corrected AFTER | Replay AFTER |
|---|---:|---:|---:|---:|
| Exact ordered stream equality |18/177|66/177|114/177|141/177|
| Numeric count equality |93/177|177/177|177/177|177/177|
| Limited projection equality |81/177|81/177|129/177|156/177|

Normalization preserves ordered semantic OBS fields and transaction identity, no sorting. Limited projection excludes selected-name metadata and is NOT full equality. Raw, normalized, summary and individual assertion/comparison records retained under after-replay/.

### Fixed multiplicity, remaining distinct-name order mismatch

Public singleton tx0 remains exact. Public repeated-identical-name tx5 `/market?HaMpEr=APRICOT&HaMpEr=APRICOT` now exact: both later `2|2|HaMpEr|ARGS_GET_NAMES:HaMpEr`. Lower repeated-name tx13 `/market?HaMpEr=APRICOT&hamper=PLUM&HaMpEr=PEACH` now exact, both later `3|3|HaMpEr|ARGS_GET_NAMES:HaMpEr`.

But lower/mixed tx12 `/market?HAMPER=PLUM&hamper=PEACH&HaMpEr=APRICOT` still NOT exact:
- Native fruit `HaMpEr|ARGS_GET_NAMES:HaMpEr`, later `3|3|HaMpEr|ARGS_GET_NAMES:HaMpEr`.
- Rust fruit `HAMPER|ARGS_GET_NAMES:HAMPER`, later `3|3|HAMPER|ARGS_GET_NAMES:HAMPER`.

Multiplicity now agrees, selected physical name/order does not. Lower/mixed tx8 `/market?hamper=APRICOT&HAMPER=APRICOT`: native fruit/final selected name HAMPER; Rust hamper; both counts/hits2. Altered basket-label cases reproduce same mismatches. Public11/12, lower13/15, mixed13/15 exact; all inline-reset variants15/15 exact. This is in-scope slash behavior, not solely the outside-scope literal control. Separate literal control remains OPEN (7/15 exact for each label set); ARGS_GET value metadata remains outside scope (4/15 exact,15/15 limited equality). Not a general compatibility claim.

## Separate command outcomes and limits

- Build: `cargo build --locked -p modsec --example t2268_pair`, exact endpoint/default stable debug configuration: PASS (after-replay-build.log).
- Comparison: `python3 run-after-replay.py`; `python3 analyze.py after-replay`: PASS for checks described above; actual differences retained, not asserted away.
- Engine tests, Clippy, formatting and Safety: NOT run or claimed. Author owns product checks.

Allowlisted compiler/lock/source versions in after-replay-environment.txt; original native versions/options remain in environment.txt. No full environment or credential collection. Finite benign ordinary fruit-label pass/log observations only; no traffic, intervention calls, security experiments, official/CRS corpus, instrumentation, acceptance or independent verification. Original report limitations still apply. Historical file continuity limitation explicitly disclosed. Physical files preserved this turn at /tmp/t2268-pair; archive durable if future turn resets them.
