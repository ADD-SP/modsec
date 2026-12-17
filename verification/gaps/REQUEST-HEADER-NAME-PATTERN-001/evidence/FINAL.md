# Requested checkpoint repeat: participating-author evidence

AFTER exact verified disposable clone HEAD: 403d0fd63f1b174999f2ea674e4fc4a8bb213d4e.
BEFORE actual task fork: 1e40bc75ac8961c8f5174e39a0794acd00ea228a.
Measurement by agent-5455; not independent review, Safety or acceptance.

The earlier AFTER.md describes 661ff79e only. This FINAL.md supersedes its endpoint
for the newest measurement, not its historical observations. Raw intermediate
records now have -661ff79e names. Current -after records and comparison.json refer
to 403d0fd6. Original BEFORE files remain unchanged.

Restored archive f49b29cd-06bc-458d-bd7f-0ab8dd1f255a after disposable /tmp reset.
No across-turn physical inode continuity claim. All eleven original manifest hashes
verified true (checks-final.json); did not rerun setup.py or regenerate rules.
Both recompiled clients read the same restored physical rules.conf and inputs.tsv
per variant. No product changes; disposable source has only the untracked client.

## Actual measurements

All three configurations accepted on both engines (native load return 19).
27 fresh transactions: complete ordered retained-message equality 15/27,
selected-message equality 15/27, control-message equality 27/27. BEFORE was 6/27,
6/27, 27/27 respectively. Native v3.0.17 raw stdout remains byte-identical to
original native BEFORE for all three variants. Rust raw stdout is byte-identical
to the earlier 661ff79e AFTER on all three variants. Thus the twelve residual
ordered effect / retained-name differences described in AFTER.md still apply:
asymmetric, asymmetric-reverse, samecase, samecase-reverse, across nested, flat,
and altered labels. These are actual mismatches, not passing assertions.

API-specific phase returns remain Rust Continue and C++ 1. Rust final public TX
read remains seed. Native intermediate trace is observed through public messages,
not private collection calls. Comparison keeps order, case, names, values, IDs and
trace text. Raw stderr retained separately; random IDs normalized only as described
in REPORT.md. Do not equate native numeric return and Rust enum representations.

## Reproduction and checks

sh reproduce-final.sh EVIDENCE_ROOT CLEAN_DISPOSABLE_CLONE_AT_403d0fd6
Script asserts full SHA. Compile native.cpp with c++ -std=c++17 and pkg-config
modsecurity flags; compile client.rs as modsec example t2307_pair using locked
workspace dependencies. Actual measured Cargo target was /workspace/target for
cache reuse; portable script uses SOURCE/target. Both builds exit 0; build-final.log.
Run both binaries on each shared variant root; compare.py produces normalized
records and comparison.json. Environment-final.txt is a nonsensitive allowlist.
No product tests, Clippy, formatting or Safety checks were performed or claimed.

Limits: only these finite ordinary fruit-label pass/log/setvar request-phase
measurements. Original public example provenance/projection limitations in
REPORT.md remain. No full response/mixed-example compatibility claim. No malformed
selector measurement: outside assigned ordinary-input scope. No network,
intervention calls, instrumentation, private API or vulnerability research.
Source-only archive excludes executable native. Product untouched; no commits.

## Archive provenance

This file and its companion evidence were integrated from the Driver-granted source
archive `e6e48e0c-f439-4689-9a38-63968e139f71` (SHA-256
`ed18e889f0b88cfbdbcf26af77ce9573d0650923f70b45371f045e19508d56e5`). The archive
was extracted to a temporary directory and every file compared byte-for-byte with
its committed counterpart under this evidence directory; all matched. This records
archive provenance only and does not elevate participating-author measurements to
independent review or Safety evidence.
