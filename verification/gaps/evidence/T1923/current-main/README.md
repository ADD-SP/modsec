# T-1923 paired public-fixture reconstruction on integrated main

This is participating author evidence, not independent verification or safety clearance. It does not claim the unavailable original private fixture was recovered. It contains both (a) the exact public-source fixture/client blocks transcribed from #923 comment #7780760202, rebuilt and run against the current parent and candidate (`public-recovery/`), and (b) the separate bounded 22-case reconstructed matrix from `../paired.tar.gz`. Both use ordinary synthetic fruit labels locally; no external targets.

## Revisions and method

- Before-feature integrated main: `1e40bc75ac8961c8f5174e39a0794acd00ea228a`.
- Candidate (exact checked-in head): `cfe96a59bcfcaf11cff1d948f6c829990440a0d1`.
- Both clients were rebuilt from these exact Rust source trees. The native client was rebuilt and linked through the installed unmodified ModSecurity v3.0.17 public API (`pkg-config` reported 3.0.17); library SHA-256 and toolchain versions are in `toolchain.txt`.
- Native and Rust clients received the same physical `labels`, `counts`, `counts-values`, TSV cases, and keys from the checked-in reconstruction. Raw stdout/stderr and build stdout/stderr for both revisions are in `raw-results.tar.gz`; `checksums.txt` covers the evidence files. No value/name/message/tag normalization was applied. Comparison uses exact decoded message records and TX entries; the raw phase returns are retained but not equated.
- Reproduce the parent: `SHA=1e40bc75ac8961c8f5174e39a0794acd00ea228a REPOSITORY=/path/to/checkout bash verification/gaps/evidence/T1923/current-main/reproduce.sh`.
- Reproduce candidate: `REPOSITORY=/path/to/checkout bash verification/gaps/evidence/T1923/current-main/reproduce.sh` (default exact candidate SHA).
- The script prints one temporary result directory per run. Compare exact client records with `python3 verification/gaps/evidence/T1923/current-main/compare.py <parent-results> <candidate-results>`. `raw-results.tar.gz` contains captured stdout/stderr from both revisions; `compare.py raw/` reproduces the committed summary.
- The Rust build uses the chosen revision's own Cargo.lock. The earlier artifact's cross-revision lockfile byte comparison was intentionally not carried forward because current main has a different lockfile.

## Exact public-source recovery

Before the additional 66-snapshot matrix below, the exact public blocks from `../original-public-repro.md` were source-rebuilt on both revisions. The input declares 35 label rules and 9 count rules and runs the 12 public transactions (36 phase snapshots per config). See `public-recovery/README.md`, the checked-in extraction/rebuild script, raw outputs, comparator, and checksums. Exact MSG+TX equality was parent 26/36 labels and 36/36 counts, versus candidate 36/36 labels and 36/36 counts. This directly reconfirms the public retained-logdata counterexamples on current candidate. Current main already has the count behavior at its parent; this PR does not change it. The private original bundle remains unavailable.

## Observations

`compare.py raw/` reports exact MSG+TX equality:

| Revision | labels | counts (with MATCHED_VAR_NAME) | counts-values (numeric value only) |
|---|---:|---:|---:|
| Before-feature main | 46/66 | 0/66 | 66/66 |
| Candidate | 61/66 | 0/66 | 66/66 |

The 15-snapshot label improvement is limited to the retained matched-value association addressed by this task. The five candidate label differences are count-name presentation (`RESPONSE_HEADERS_NAMES:regex(^X-Basket$)` versus Rust's slash-delimited pattern spelling) in logdata; TX observations agree. The separate case-variant predicate miss in the older candidate is not reproduced in this reconstructed matrix on integrated main or this candidate; this observation does not attribute that mainline behavior to T-1923 or close the historical Gap without the original fixture/independent replay.

For `counts`, all reconstructed numeric count values agree; the full-record mismatches are the separate regex matched-name spelling and corresponding TX name field. For the values-only control, all numeric counts and records match. This differs from the earlier pre-main candidate `4796d030d07de335d6ab880f95bb4c0a9969786c`, where the reconstructed anchored-name count control was observed as zero in Rust versus native 1/2. Integrated main already shows the corrected values at its pre-feature parent; T-1923 changes no count behavior. The former case-variant predicate miss likewise does not recur in this reconstruction at the main parent or candidate. Original public count/case counterexamples and the complete private source fixture are not fully replayed here, so retain those Gap records without claiming historical closure; count-name formatting remains separately observed.

Only ordinary offline synthetic fruit pass/log cases were run. No official corpus, security/vulnerability tests, instrumentation, interventions, ABI/unsafe probes, forced failures, or external traffic. This report is finite and is not universal compatibility or §6.4 evidence.
