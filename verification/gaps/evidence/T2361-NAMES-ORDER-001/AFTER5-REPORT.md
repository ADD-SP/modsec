# T2373 paired author evidence: AFTER5

Participating Designer measurement, **not independent verification**. Rust exact endpoint `d2a68f358a359ad0acc41c4c75a79783c2b8247f`; job `job-0000000000004467` verified HEAD and succeeded. Clean disposable source checkout with inherited Cargo settings and warmed artifacts, not an uncached build. Only scratch public client added; production source diff empty.

## Results

- Preserved historical 103 transactions: ordered normalized public observations equal in all 103; numeric counts and later hit counts equal in all 103.
- Additional design controls: 13/16 complete ordered streams equal (trace 6/8; changed labels 7/8). Later phase-2 TX, counts and physical hit trace agree in all 16. Three header scalar/name differences remain:

| Query field names in source order | Native header scalar | Rust header scalar |
|---|---|---|
| MeLoN,melon,MeLoN,melon | melon | MeLoN |
| melon,MeLoN,melon,MeLoN | MeLoN | melon |
| MiRaBeLlE,mirabelle,MiRaBeLlE,mirabelle | mirabelle | MiRaBeLlE |

Exact query bytes in `design/trace.uris`; rules in `design/trace.conf` and `design/labels.conf`. Exact public records and differences in `after5-design/normalized.json`. Native later scalar equals native header scalar in these controls; Rust later scalar agrees with native. Thus header retention is still observably different. Do not infer whole-feature compatibility from the 103 equal original controls. Observations are separate from assertions: subprocess, endpoint, unchanged-input and hash checks passed; full-stream equality is false for 3 additional transactions.

## Provenance and reproduction

Native unmodified installed v3.0.17 public records were measured earlier on shared physical rule/input files; reused unchanged for this endpoint, NOT rerun in this job. Native client source and earlier raw records remain in this bundle. Inputs restored byte-for-byte from artifact `9f9a2fab-5ac5-4479-a8ed-f89e8b85d255`; no cross-turn inode continuity claimed. Within this Rust run physical identity was checked before and after. Earlier BEFORE endpoint and public-example scope/unspecified historical bytes remain documented in original reports, not relabeled as current measurements.

Build: `cargo build --locked -p modsec --example t2373_pair` passed. No product tests, Clippy, formatting, coverage or safety checks performed by Designer. Build/run logs included. Environment collection limited to earlier explicit nonsensitive version/build/path allowlist.

For reproduction extract this source-only bundle at `/tmp/t2373-pair`, verify a disposable checkout at the exact endpoint, copy `client.rs` into its `crates/modsec/examples/t2373_pair.rs`, build using the command above. From `/tmp/t2373-pair`, run `python3 run_after.py /path/to/checkout reproduced-results` and `python3 analyze.py reproduced-results`. For the 16 new controls use `python3 design/reproduce.py /path/to/checkout reproduced` (rebuilds both public clients; compares newly measured native and Rust with the same physical files). Historical outputs remain separate. Native compile uses `g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native` in the appropriate client directory.

No traffic, intervention calls, official scenarios, instrumentation, security testing or product edits. Finite synthetic ordinary fruit pass/log rules only. Source design recommendation in `design/REPORT.md`: retain every successful physical occurrence and use final successful context, not deduplicated spellings. Findings delivered directly to author for correction; no implementation supplied.
