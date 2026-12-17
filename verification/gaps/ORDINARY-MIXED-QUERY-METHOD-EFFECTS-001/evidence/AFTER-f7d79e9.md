# T-2238 paired author evidence: first production checkpoint

Participating Engineering Designer measurements, **not independent verification**, review, approval or safety evidence. No product changes, commits, instrumentation, interventions or Cargo tests. Only local ordinary synthetic fruit pass/log public-interface executions. Read BEFORE.md for complete input/public-comment provenance, clients, configuration, assertions and limitations.

## Exact endpoints and physical-input limitation

BEFORE source: actual task fork `7d86a62ff85ae688d389ff7f2fa8720cda1e6959`. AFTER source: author-requested production checkpoint `f7d79e9afdff30efd41a836f65dd88583d3a32f7`. `/tmp/T2238-after` was freshly cloned with --no-hardlinks and checked out detached at that exact commit; git status was empty before adding only the public consumer example. `results/after/revision.txt` records actual endpoint. Primary `/workspace` product tree was not modified.

**Original physical inputs did not survive the turn boundary.** At AFTER turn start, `/tmp/T2238-pairs` was absent. Restored original source-only BEFORE artifact `ca44efc2-2b32-4f42-90a9-186da892ff06`, SHA256 `f883d2cb786acdbeb0a59f7e2ba787c84b8f209929721ad8456eb702b11ba37f`, rather than regenerate inputs. All restored configuration/transaction sizes and SHA256 match the recorded BEFORE inventory. Cannot claim original inode continuity across turns. Both AFTER clients consumed the same restored physical files, unchanged in dev/inode/size/hash throughout this turn. `check-preservation.py` checks this explicitly. This is a disclosed deviation from the physical-file-across-turn requirement, not a claim of literal compliance.

Recompiled native public client against installed unmodified v3.0.17 and remeasured only to restore paired shared-physical-file evidence in this new workspace. Original native records retained under `results/native-before`; every raw native TSV (including adapter/stage returns and ordered message snapshots) is byte-identical to the new native record. Native stderr contains unnormalized unique IDs and is retained separately; not treated as exact log-sink equality. Versions match BEFORE in the recorded allowlist (versions-after.txt); no full environment collected. Version client again returns ModSecurity v3.0.17 (Linux).

## Measured results

12 configurations x15 ordered transactions =180 transactions per endpoint,900 cumulative phase-call snapshots. BEFORE660/900 vs AFTER815/900 agree; **zero newly unequal snapshots** relative to BEFORE. These are finite deterministic observations, not random/unique acceptance counts. Scalar public fixture separately15/15 before and after.

| Configuration | BEFORE /75 | AFTER /75 |
|---|---:|---:|
| public_mixed |40|60|
| public_mixed_nocapture |40|75|
| reverse |40|60|
| reverse_nocapture |40|75|
| reduced |40|75|
| named |75|75|
| named_nocapture |75|75|
| multi |60|60|
| altered |65|65|
| altered_reverse |65|65|
| altered_nocapture |65|75|
| target_added |55|55|

Original equal-repeat mixed example now matches native: one retained fruit message, n3, `path=seed/Persimmon/Persimmon/Mulberry`, `pairs=start[1:Persimmon][2:Persimmon][3:Mulberry]`, final capture Mulberry. No-capture effects now n3 and three assignment rounds without extra retained message. Reduced configuration agrees completely. Adapter positive controls, miss/empty/absent event-free controls, ordinary retained message multiplicity<=1 and fresh-transaction independence assertions pass on both sides. Public scalar known-answer assertions pass.

**Residual in-scope ordering differences remain, not a complete repair:**

- `public_mixed/distinct`: query `parcel=Persimmon&parcel=Rambutan`, method Mulberry. Native `path=seed/Rambutan/Persimmon/Mulberry`, pairs `[1:Rambutan][2:Persimmon][3:Mulberry]`; AFTER `path=seed/Persimmon/Rambutan/Mulberry`, pairs `[1:Persimmon][2:Rambutan][3:Mulberry]`. Both n3, one retained event and final capture Mulberry.
- `reverse/distinct`: native `path=seed/Mulberry/Rambutan/Persimmon`, final capture Persimmon; AFTER `path=seed/Mulberry/Persimmon/Rambutan`, final capture Rambutan. Both n3, differing ordered pairs as paths indicate.
- altered `basket=Tamarind&basket=Ugli`, method Sapodilla: native query order Ugli/Tamarind vs AFTER Tamarind/Ugli. Reversed selector has native final capture Tamarind vs AFTER Ugli.
- These differences are visible in retained fruit logdata and later witnesses, not just private intermediate state. Full per-case/phase raw records and losslessly decoded normalized-after.json identify all85 unequal AFTER snapshots; comparison-summary.json lists identifiers. Multi and target-added residuals already existed BEFORE and remain out of this repair's stated scope.

## Reproduction and check accounting

From extracted evidence root (do not rerun make.py):

```sh
git clone --no-hardlinks /path/to/repository /tmp/new2238-after
git -C /tmp/new2238-after checkout --detach f7d79e9afdff30efd41a836f65dd88583d3a32f7
bash run-native.sh
bash reproduce.sh /tmp/new2238-after f7d79e9afdff30efd41a836f65dd88583d3a32f7 after
python3 compare.py before after
python3 check-scalar.py before after
python3 screen.py
```

Original restored inventory refers to this measured filesystem, so `check-preservation.py` is a check of this run's identity, not an expectation for new extraction inodes. Rule/input hashes remain reproducible.

Build: native g++ -std=c++17 -Wall -Wextra via pkg-config PASS; runtime/version client PASS; Rust locked debug consumer build with RUSTFLAGS=-D warnings PASS at exact AFTER SHA (21.02s reported). Logs retained. Execution: all180+3 transactions per endpoint ran, all rules loaded; comparison commands exited0 because comparison enumerates differences rather than claiming compatibility. Tests/Clippy/formatting: not run, no inference from build or execution results. Author owns production tests/docs. No full workspace, corpus, official suites, chain, arbitrary variable families, audit/error-sink equivalence, concurrent/persistent state or phase4 witness coverage. Other limitations in BEFORE.md still apply.
