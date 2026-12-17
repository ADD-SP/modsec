# T-2317 final-checkpoint AFTER comparison

Participating Designer evidence, not independent verification. The complete source-only package is retained in this directory (`raw/final/`, clients, raw ordered observations, normalized results, and input-byte manifest); see `REPORT.md` for provenance, exact commands, tool versions, limitations and the paired BEFORE evidence.

- Actual task baseline: `c41bda30222d195c86e58476e6587fd3bf2c23b8`.
- Final product/test checkpoint: `c0ae1b9c4b753bf11c59e8435e60e4c86197291f`; production method unchanged from `b535c3a855090f3fe774de0619a44bc4251c9553`; final commit only adds its public PATCH regression.
- BEFORE used unmodified installed ModSecurity v3.0.17 plus Rust public API. AFTER was Rust-only. The unchanged native BEFORE records are reused as the reference; native was not rerun for AFTER.
- 50 loads (48 accepted, 2 rejected), 144 transactions, 233 ordered message pairs: 233/233 projected message-severity values match native; optional Rust action severity metadata remains unchanged. Exact `severity:-1` negative cases remain rejected.
- Exact public PATCH example: `before/public-comment-7803124142.md`. Omitted severity gives `pear=;plum=255` and projected message severity 0; explicit `severity:0` gives `pear=;plum=0`. No absent-as-zero normalization is applied to `RuleMessage::severity`.
- Physical inputs were restored byte-for-byte from the archived BEFORE bundle after temporary files were lost; manifests match. Original inode continuity is not claimed.

The Designer rebuilt the final source checkpoint in a disposable extraction and ran the public Rust observer, `python3 run.py final rust-only`, and `python3 compare.py final`; commands and allowlisted versions are preserved in `REPORT.md`, `versions-final.txt`, and raw build records. No product tests, Clippy, formatting or Safety checks are claimed by the Designer; the author records those separately in the PR. No claim is made for host log delivery, audit serialization, internal execution order, or broad compatibility.
