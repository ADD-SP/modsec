# T-2373 combined author BEFORE/AFTER evidence

Participating Engineering Designer measurement, **not independent evidence**. Product untouched; no implementation commits or product tests run by this Designer.

## Endpoint and measurement provenance

- BEFORE actual task fork: `5999439bb1d38ace61d25742069b60f206eac375`. Original measured bundle artifact `d2e0a80f-6899-4429-bfc1-ab36b21854e8`, SHA256 `959db4e2e02254d45a348af6512714b77f0385e7f1ff900516748b52698bc49c`.
- Requested AFTER: `f9f241da708c6d8f02a1df2ef6fedd42788624cd`. Verified primary HEAD, exported via `git archive <SHA> | tar -x -C /tmp/t2373-after-source`; added unchanged archived `client.rs` only as disposable `crates/modsec/examples/t2373_pair.rs`. Product primary remains untouched.
- Only Rust AFTER was measured this turn. BEFORE native raw observations reused verbatim; `run_after.py` copies them and `compare_endpoints.py` asserts native normalized rows unchanged. No repeated BEFORE or native execution for packaging. Installed native library and Cargo.lock hashes match original; allowlisted current environment in after-environment.txt.
- Physical scratch files did **not** survive environment reprovisioning across turns (already disclosed earlier, and again on this turn). Immutable archive bytes restored. Therefore no claim of original inode continuity between historical BEFORE and AFTER, nor simultaneous new two-engine AFTER execution. Identical archived bytes, public source blocks, original shared-file identities and new Rust file identities retained. No fixture regeneration or edits. This is a limitation against the requested physical continuity; immutable bytes and endpoint provenance remain reproducible.

## Results: actual ordered observable behavior

103 paired transactions per endpoint. BEFORE 91/103 exact projected ordered streams agree; AFTER **89/103** agree. AFTER retains **14 differences**, including two previously equal controls. Numeric selected counts and later per-hit totals agree 103/103 at both endpoints. Changes affect 14 Rust streams; zero previously unequal full streams become equal, two previously equal streams regress.

| Config/input | Transactions | BEFORE unequal | AFTER unequal |
|---|---:|---:|---:|
| original-original |12|0|1|
| lower-new |14|1|2|
| literal-new |14|0|0|
| lower-extra |9|3|3|
| upper-extra |9|3|3|
| reset-lower-extra |9|3|3|
| reset-upper-extra |9|0|0|
| restricted-extra |9|0|0|
| labels-extra |9|2|2|
| literal-extra |9|0|0|

Original public lower-new index10 `/orchard?melon=GUAVA&mango=PLUM&melon=PEACH`:

| Endpoint | Header rule236105 | Body rule236106 |
|---|---|---|
| native BEFORE (reused) | `mango\|ARGS_GET_NAMES:mango` | `3\|3\|mango\|ARGS_GET_NAMES:mango` |
| Rust BEFORE | `melon\|ARGS_GET_NAMES:melon` | `3\|3\|melon\|ARGS_GET_NAMES:melon` |
| Rust AFTER | `mango\|ARGS_GET_NAMES:mango` | `3\|3\|melon\|ARGS_GET_NAMES:melon` |

Thus retained header candidate changes toward native, but later TX witness is still different. Reversed mango/melon and changed mulberry/mandarin labels exhibit the same split; changed fruit payloads do not eliminate it. Counts/hit totals alone cannot establish correctness.

Two new mismatching streams:

1. lower-new index9 `/orchard?MeLoN=GUAVA&melon=PLUM&MELON=PEACH`: native header `MELON|ARGS_GET_NAMES:MELON`; AFTER Rust header `MeLoN|ARGS_GET_NAMES:MeLoN`. Both later `3|3|MELON|ARGS_GET_NAMES:MELON`. BEFORE agreed entirely.
2. original-original index8 `/market?hamper=APRICOT&HAMPER=APRICOT`: native header `HAMPER|ARGS_GET_NAMES:HAMPER`; AFTER Rust `hamper|ARGS_GET_NAMES:hamper`. Both later `2|2|HAMPER|ARGS_GET_NAMES:HAMPER`. BEFORE agreed entirely. This is a regression within the original public HaMpEr controls, not only the new interleaved example.

Full ordered raw and normalized records in before-results/ and after-results/. endpoint-changes.json includes every changed Rust transaction with native, BEFORE and AFTER rows. Normalization and exact public input provenance remain as described in original REPORT.md; no sorting, no payload rewriting, no invented internal-order claims.

## Assertions vs measured compatibility

Rust locked example **build passed** (after-build.log). All 103 executions completed and adapter known-method/known-URI count assertions passed; numeric/hit equality assertions passed. The **full ordered compatibility assertion would fail in 14/103 transactions**. Scripts report differences rather than asserting complete compatibility; this is not a passing production regression. Author reported an existing product regression failure; Designer did not run it and does not claim its execution. No workspace/regression test, Clippy, fmt, safety, audit, performance or independent verification claimed here.

## Reproduction and boundaries

Extract combined bundle at `/tmp/t2373-pair`. For a fresh full BEFORE measurement use original reproduce.sh and a disposable clean checkout of exact BEFORE fork. For the measured Rust-only AFTER and reused native baseline use `bash /tmp/t2373-pair/reproduce_after.sh /path/to/disposable-exact-after-checkout`. Existing original public client sources compile against public interfaces only; no archived executable used. Reproduction may create new native measurements, but these must not be relabeled as historical originals. compare_endpoints.py compares the preserved measured endpoints, not the reproduced output directory.

Inherited Cargo settings retained. No clean-target deletion or uncached build claim. Native C++ source uses pkg-config modsecurity, public processURI(uri,method,version), m_rulesMessages and log(); Rust uses tx.messages(). Ordinary finite synthetic pass/log only; no network traffic, interventions, corpus/scenario execution, instrumentation, safety/vulnerability research or production dependency changes. All original REPORT.md scope limitations remain. Source-only bundle contains no executables or source checkout, no full environment/cache dump, no credentials. Version and hash allowlist only. This evidence does **not** establish a completed fix or conformance.
