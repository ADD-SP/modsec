# Source-rebuilt public #923 recovery on current main

This is a new author-run paired consumer using only the verbatim public-source blocks transcribed from #923 comment #7780760202 in `../../original-public-repro.md`. It does **not** access or claim to recover the restricted private fixture bundle. The only runtime cases are the public report's ordinary local synthetic fruit-label transactions.

## Exact runs

- Before-feature integrated-main parent: `1e40bc75ac8961c8f5174e39a0794acd00ea228a`.
- Candidate: `cfe96a59bcfcaf11cff1d948f6c829990440a0d1`.
- Reproduction: `SHA=<exact SHA> REPOSITORY=/path/to/repo bash verification/gaps/evidence/T1923/current-main/public-recovery.sh` (default candidate SHA). The script extracts exact public `labels.conf`, `counts.conf`, `cases.tsv`, `keys.txt`, `native.cpp`, `rust.rs`, and comparator source blocks from the checked-in transcription; builds the Rust public consumer and standalone native public-API consumer; uses the same fixture files for both.
- Native runtime is installed unmodified ModSecurity 3.0.17. Native parser loaded 35 label rules and 9 count rules on both revisions; Rust loaded each config successfully. The command matrix and raw outputs/build logs are retained in `raw-results.tar.gz`, checked by `checksums.txt`. Toolchain/runtime identity is in the parent `toolchain.txt`.
- Comparator checks exact ordered MSG and TX lines grouped by transaction and phase. No name/value/message/tag normalization is performed. It intentionally does not equate native numeric phase return values to Rust enum names. The inputs are not uploaded or sent to any external target.

## Results

| Config | Parent exact MSG/TX snapshots | Candidate exact MSG/TX snapshots |
|---|---:|---:|
| Public `labels.conf` | 26/36 | 36/36 |
| Public `counts.conf` | 36/36 | 36/36 |

The ten public label mismatches present at the current-main parent are absent at the candidate; retained-logdata observations agree across all 36 candidate snapshots, with the existing TX/readback records also exact. This confirms the scoped public counterexample on the rebuilt current candidate. Count observations match at both revisions; this PR does not alter the count rules or count behavior. The full original private fixture and all its historical environments were unavailable, so this is a source-derived replay of the public final cases, not a byte-for-byte reconstruction of the private artifact. These are participating author observations, not independent main verification or Gap closure.

No official corpus, resource failures, exception tests, instrumentation, ABI/unsafe probes, interventions, security/vulnerability tests, or external traffic were used.
