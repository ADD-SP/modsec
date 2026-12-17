# Exact published checkpoint AFTER: 3a4f0fc

Participating Designer agent-5239 measured Rust PR #1073 head
`3a4f0fc9e66bf7837dad64aa5d5caf4658e92131` on 2026-12-17 UTC.
This is participating-author evidence, NOT independent verification.
Publication was confirmed with read_pr.head before measurement.

## Reproduce

After extracting this source-only archive:

```
bash reproduce.sh /workspace 3a4f0fc9e66bf7837dad64aa5d5caf4658e92131 after-3a4f
```

The script clones a clean disposable local source checkout and asserts its exact
endpoint, verifies frozen shared input/client hashes, then compiles/runs the Rust
public-API client with locked dependencies and RUSTFLAGS='-D warnings'. Build and
execution passed. Adapter sanity assertions passed, separately from comparison.
No native rebuild/rerun was performed: before/native.raw remains the original
unmodified installed v3.0.17 measurement at the actual task fork comparison.
Original BEFORE endpoint: `94ad2be147ed42222551de1524822379c449952c`.
Earlier endpoint records retain their original provenance and are not relabeled.

## Actual observations

All 12 configurations load on both sides. Ten configurations / 30 transactions
match; two configurations / six transactions differ (BEFORE: 2/12 and 6/36).
This head's Rust raw observations are byte-identical to after-81d4/rust.raw.

- Reconstructed public msg gives label=apricot; subsequent phase2/3/logging
  records and phase returns match native. Public original fixture was unavailable;
  this reconstructs the published phenomenon, not its exact original input.
- Selected msg/logdata, altered member/flavor and quince label, wrong-key then
  reselect, same-rule write/read and fresh transactions match frozen native.
- Bound absent and present-empty both expand to empty text but different public
  predicate records discriminate absence from an existing empty value.
- Empty key via initcol:resource using the empty header yields empty-key=apricot;
  unbound read yields unbound= without the positive fruit record. These are
  distinct observable configurations, not evidence for unbound writes.
- Separate existing boundaries remain: empty operator operand omits native
  predicate rule 882013; empty setrsc key raises InvalidCollectionKey followed
  by PreviousExecutionFailed rather than native continuation. Neither is hidden
  by successful label readback or counted as a match.

See after-3a4f/{endpoint.txt,input-verification.txt,rust.raw,rust-build.log,
versions.txt,native.normalized.json,rust.normalized.json,comparison.json,
summary.txt}. Normalization/protocol and original raw native data are retained
in REPORT.md and before/. No equal-intervention shortcut is used.

## Limitations and physical continuity

The turn's filesystem reset removed prior scratch files. Source/inputs and
frozen native data were restored from artifact
87e20901-3707-4bd5-ae57-bc817b4829ad, byte-identically (all SHARED.sha256 entries
pass). Original BEFORE/native and Rust used shared physical files then; AFTER
uses restored identical bytes, NOT original inode continuity. No native rerun
was performed to disguise that limitation. Current shared physical files remain
in /tmp/t2215-restored; this archive preserves bytes, not inode identity.

Only finite local ordinary synthetic fruit pass/log inputs, public APIs, no
instrumentation, traffic or intervention calls. No general conformance or
audit/error-log parity claim. Primary checkout untouched. No product edits,
commits, test-suite, Clippy, formatting, coverage or Safety assessment performed.
Build and client execution are the only current check claims; allowed versions
and build configuration are recorded separately in after-3a4f/versions.txt.
Historical reports remain historical where they describe older current heads.
