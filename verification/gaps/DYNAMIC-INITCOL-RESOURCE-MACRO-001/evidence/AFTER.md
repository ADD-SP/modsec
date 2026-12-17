# Author paired AFTER evidence — 8973063

Participating designer agent-4970, NOT independent verification or acceptance.
Exact requested production checkpoint: 8973063cb5a90a8b87af1372d0f738ce8a8168be.
BEFORE task fork: b23289e6502afcd9ecd9aa56220e2dfe5964bd8d.
Fresh local disposable source `/tmp/t2104-reproduction.LBri1l/source`, new isolated
target; actual endpoint verified in after-endpoint.txt. The only source checkout
addition is the public Rust evidence client in that disposable clone. Product
/workspace remains untouched (clean git status); no implementation commits.

## Actual result

All five configs load in both engines. All 60 transactions actually ran.
For **each** bare, prefix, mixed selector spelling, literal and TX config:
12/12 ordered retained rule-message arrays equal and 12/12 paired successful
connection/header/body returns. Native remeasured normalized records equal BEFORE.
AFTER observable compatibility assertion **passed**, with zero differences in
comparison-after.json. BEFORE known-answer assertions also passed; their printed
summary describes the old dynamic mismatch, not the current AFTER outcome.

Bare empty-write now succeeds and stores plum. Later absent-read, empty-read and
empty-last observe label=plum on BOTH engines; visible-plum rule messages also
agree. Rust-only binding getter returns Some("") for those empty/absent bindings,
but native has no corresponding public getter: infer native scope visibility
from subsequent rule messages, not fabricated native host readback.
Repeated values (including empty) and mixed header-name case retain measured
last-supplied-value behavior in these finite ordinary fruit inputs. Literal/TX
controls remain equal. Raw methods, ordered headers and exact phase returns are
preserved in inputs.tsv and both *.raw.tsv; clients unchanged.

## Reproduction

```
bash t2104-evidence/reproduce.sh /workspace 8973063cb5a90a8b87af1372d0f738ce8a8168be after
python3 t2104-evidence/compare-after.py
```

Use local repository containing exact SHA. Both consumers read SAME physical
restored *.conf, cases.txt and inputs.tsv; hashes verified before/after, without
regeneration. Source-built C++ uses pkg-config modsecurity; installed public
runtime reports ModSecurity v3.0.17 (Linux). See versions-after.txt, raw VERSION
records and after-build.txt. Locked dev client build succeeded. Compatibility
assertion checks ordered ID/message/logdata and public phase-success classes;
raw native URI/header-add returns have no separate Rust equivalents. Rust
connection setup uses defaults rather than native explicit loopback context;
rules do not inspect connection values. README documents other non-comparability.

Prior /tmp files did not survive workspace replacement. Restored hash-verified
combined artifact 04c99f51-d04c-4a7e-a99f-fec5efad329a (archive SHA256
0296ffcd9970e1df52cb19cf17b139a53567993ffb48ccd4b6bd34690fdb7f8b).
Cross-turn fixture byte identity verified; physical inode continuity NOT claimed.
Current exact physical files remain /tmp/t2104-evidence; prior 86741c results
retained under prior-86741c. This supersedes that checkpoint's remaining-empty-key
failure only for measured scope. Original BEFORE and 3d434ec records remain.

Only nonsensitive allowlisted versions/settings/hashes collected. Source-only
archive excludes binaries, targets and caches. No suite, product test, Clippy,
formatting, coverage, safety or independent acceptance claims. No traffic,
interventions, instrumentation, credentials or real policies. Request phases and
retained rule messages only: no expiry, other stores, audit/full stderr semantic
comparison or general compatibility assertion. Native stderr retains synthetic
IDs and local source paths; normalization does not equate those IDs with Rust.
