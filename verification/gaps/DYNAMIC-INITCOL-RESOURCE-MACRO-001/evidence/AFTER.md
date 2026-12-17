# Author matched AFTER evidence (not independent)

Exact measured production checkpoint: 86741c1813c572cf34d35ecbe47a3fd19ffbc234.
Fresh disposable source /tmp/t2104-reproduction.AKA8Gm/source and empty isolated target.
BEFORE base b23289e6502afcd9ecd9aa56220e2dfe5964bd8d. Product untouched.

Five configs, twelve ordered separate transactions each; all load on both.
Native normalized records exactly match BEFORE (including all recorded returns).
Public runtime version ModSecurity v3.0.17 (Linux).

| Configuration | Equal ordered messages | Paired successful header/body phases |
|---|---:|---:|
| bare | 8/12 | 11/12 |
| prefix | 12/12 | 12/12 |
| mixed selector spelling | 12/12 | 12/12 |
| literal | 12/12 | 12/12 |
| TX | 12/12 | 12/12 |

All 36 BEFORE InvalidMacro failures disappear. Remaining bare empty-write:
Rust binds Some("") then header phase Err(State(InvalidSetVar("setvar:resource.label=plum"))),
body Err(State(PreviousExecutionFailed)); native both return 1 and stores plum.
Later absent-read, empty-read, empty-last have Rust label= versus native label=plum.
Full ordered raw/normalized records and differences in comparison-after.json.
This is a remaining observable gap, NOT complete compatibility.
Initial AFTER all-equal assertion actually failed; comparison now enumerates all
mismatches without early termination. JSON after_compatibility_assertion is FAILED;
script success means report generation only. BEFORE assertions and native
BEFORE/AFTER normalized equality assertions passed.

## Reproduction

bash t2104-evidence/reproduce.sh /workspace 86741c1813c572cf34d35ecbe47a3fd19ffbc234 after
python3 t2104-evidence/compare-after.py

Use local repository containing exact SHA. Source-built unchanged public clients,
no archived executables. --locked dev build succeeded; all sixty transactions ran.
See after-build.txt and versions-after.txt. Original README describes exact
methods/conditions, normalization and non-comparable fields. No interventions,
network transactions, instrumentation or product edits. No product tests, Clippy,
formatting, safety, coverage or acceptance checks performed/claimed.

## Physical-input limitation

Earlier /tmp files did not survive workspace replacement. Restored BEFORE artifact
e4ea0bd1-416b-49a7-96fe-c12175edc3a9 with verified archive SHA256
4f2653d7e89ea260148a3b5d5f3065e2dd77751cf1c0532beb031c180c603f0e.
All six original fixture hashes verified before/after execution, no regeneration.
Both current consumers read SAME physical restored files; cross-turn byte identity
verified, cross-turn inode continuity NOT claimed. Original README describes
prior-turn preservation, not a platform persistence guarantee. Library, compiler
and lock hashes match BEFORE. Only allowlisted environment collected. Source-only
bundle excludes binaries, caches and target directories. No broad compatibility claims.

## Current-head repeat

Repeated at author-requested checkpoint 86741c1813c572cf34d35ecbe47a3fd19ffbc234.
Raw Rust records are byte-identical to prior measured 3d434ec checkpoint;
summary and differences also asserted equal. Prior observations retained with
-3d434ec names. Fresh source endpoint recorded in after-endpoint.txt.
Current native raw/normalized records also remeasured and equal BEFORE.
This turn again restored the hash-verified combined artifact because prior /tmp
was unavailable. Cross-turn physical inode continuity cannot be guaranteed.
Both current consumers used the same restored physical input files.
