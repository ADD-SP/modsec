# T-2373 author AFTER, production checkpoint 2c7f8af

Participating Engineering Designer measurement; **not independent evidence**.
This report supersedes AFTER-REPORT.md for the newly measured endpoint only;
all historical BEFORE and intermediate AFTER records remain unchanged.

## Provenance and commands

- Actual task fork BEFORE: `5999439bb1d38ace61d25742069b60f206eac375`.
- Measured Rust AFTER2: **`2c7f8af223093548a14fee5b52014d17709051e6`**.
- Verified primary HEAD exactly, then `mkdir /tmp/t2373-after2-source; git archive 2c7f8af223093548a14fee5b52014d17709051e6 | tar -x -C /tmp/t2373-after2-source`.
- Copied archived client.rs only into disposable crates/modsec/examples/t2373_pair.rs.
- Build: `cd /tmp/t2373-after2-source; cargo build --locked -p modsec --example t2373_pair` passed; inherited Cargo settings, warmed artifacts, no clean-build claim. Log after2-build.log.
- Execution: `python3 /tmp/t2373-pair/run_after.py /tmp/t2373-after2-source after2-results` passed, then `python3 /tmp/t2373-pair/analyze.py after2-results` and `python3 /tmp/t2373-pair/compare_after2.py`.
- Only Rust was executed anew. Installed unmodified v3.0.17 native observations are historical BEFORE records, copied byte-for-byte, **not new native runs**. Native normalized records explicitly asserted unchanged. No BEFORE rerun. Installed library and Cargo.lock hashes unchanged; allowlisted versions in after2-environment.txt.
- Prior combined archive ef161c3d-30f8-4bf2-b59a-f15306fb7f78 was restored. Physical files again did not survive turn reprovisioning. All restored rule, URI and client source bytes verified against that archive (after2-byte-verification.json). No original inode continuity claim; within-run identities in after2-results/identity.json. Historical BEFORE used shared physical inputs for both clients. This new Rust-only run consumes their archived identical bytes; physical continuity across turns remains a limitation.

## Measured result and assertions

103 transactions, **101 exact ordered streams agree; 2 differ**. Numeric selected counts and later hit totals agree 103/103. Compared to actual BEFORE, 12 unequal streams become equal, while two previously equal mixed-case controls regress. All 12 interleaved and changed-label mismatches from BEFORE now agree, including selected header context and later TX. Original lower-new index10 `/orchard?melon=GUAVA&mango=PLUM&melon=PEACH` now yields header `mango|ARGS_GET_NAMES:mango` and body `3|3|mango|ARGS_GET_NAMES:mango` in both measured endpoints.

Remaining mismatches:

| Input | Header rule | Native BEFORE (reused) | Rust AFTER2 |
|---|---|---|---|
| original-original[8] `/market?hamper=APRICOT&HAMPER=APRICOT` |225505|`HAMPER\|ARGS_GET_NAMES:HAMPER`|`hamper\|ARGS_GET_NAMES:hamper`|
| lower-new[9] `/orchard?MeLoN=GUAVA&melon=PLUM&MELON=PEACH` |236105|`MELON\|ARGS_GET_NAMES:MELON`|`MeLoN\|ARGS_GET_NAMES:MeLoN`|

Later TX matches native in both (`2|2|HAMPER|ARGS_GET_NAMES:HAMPER` and `3|3|MELON|ARGS_GET_NAMES:MELON`). Both header mismatches were present at intermediate f9f241d and remain here. Thus the interleaved later-effect change improves compatibility in these measurements but does not resolve all related controls.

Adapter method/URI observability assertions and count/hit equality assertions passed. Full ordered compatibility would fail 2/103; scripts retain differences instead of treating those streams as passing. Raw ordered public message projections and normalized rows in after2-results/, endpoint comparison in endpoint2-changes.json. No sorting or alteration of message payloads. Normalization and original public provenance as REPORT.md. No claims about internal evaluation order.

## Reproduction and scope

Extract bundle at /tmp/t2373-pair; run `bash /tmp/t2373-pair/reproduce_after2.sh /path/to/disposable-exact-checkout`. This uses preserved native baseline, not an archived executable. Original client sources, full fixtures, public comment blocks and historical build/measurement records retained for fresh reproduction via original reproduce.sh when required. No fresh native measurement was needed/requested here.

Product primary untouched; no implementation commits. Build and local synthetic measurement only. No product test, workspace regression, Clippy, formatting, coverage, safety or independent verification claimed. Source-only evidence; no binaries/checkouts, no full environment, credentials, network, interventions, instrumentation, corpus/scenario execution or security research. Public C++ m_rulesMessages/processURI(uri,method,version) and Rust tx.messages only. Prior report scope limitations still apply. This evidence does not establish complete compatibility or a completed regression-free fix.
