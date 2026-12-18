# TRANSFORM-BASE64-NUL-001

- Category: semantic difference; status: OPEN (implemented on main; independent
  reconciliation/revalidation pending; not self-closed).
- Discovery: e0e6d8be933755fbaf9209a8788407b0466f984e, pristine v3.0.17.
- Scope: ordinary base64Decode bytes containing conversion-produced NUL.
- Original occurrence: transformations/base64Decode.json#5 (zero-based).
- Evidence: `verification/unit-replay/evidence/t2776/exceptions.json` preserves
  exact original metadata, converted bytes, both requests/results and assertions.
  Full artifact: d59c73b9-3657-4134-a5bb-ecd803217146, job-0000000000004802.
- Input hex: `5647567a64454e686332553d005647567a64454e686332553d`.
- Discovery result: expected/native output `5465737443617365`; Rust then
  returned input unchanged (not the current fixed-main result).
- Root cause: native `src/utils/base64.cc` decode uses C-string length while Rust
  decoded the complete byte slice and retained invalid input at discovery.
  See the T-2837 reconciliation below for the already-merged repair.

Reproduce original (also runs KAT and malformed-request controls):

```sh
bash verification/unit-replay/reproduce_transformations.sh /tmp/transform-evidence
```

The adapter's prior five-name/ASCII execution policy hid this occurrence. The
policy is removed; permanent tool regression verifies unrestricted bytes,
including NUL/high bytes, and separate assertion-vs-compatibility judgment.
The original case is the current saved counterexample; no minimization claim.
Independent confirmation remains OPEN; the engine repair is already on the
assigned main, as recorded below.

Related unexecuted scope: escapeSeqDecode.json#5 is HELD, because upstream
json2bin's `\\xga` sscanf conversion has no defined hexadecimal result. This is
not a base64 failure or compatible execution. Shared phpArgsNames assertion
failures are native expectation deviations (generic factory fallback), saved
separately in the same exception records. Full UNIT completion remains open.


## T-2837 fixed-main reconciliation

Inspection of assigned main `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`
found that the repair already landed via T-2790 / PR #1340, implementation commit
`0966a87cd79f611b4aa92d7e2eeffd34b0625319`. The exact original input is already
in the permanent component regression. This record was stale, not evidence of a
new failure on fixed main. The related
[BASE64-NUL-PREFIX-001](BASE64-NUL-PREFIX-001.md) preserves earlier baseline,
repair and paired observations; neither record is closed by this reconciliation.

Design remains: bound only the strict decoder's inspection slice at the first
NUL; preserve the full original `Cow` on all rejection paths. Successful decode
replaces the whole value, including suffix; decoded NUL remains ordinary data.
The forgiving decoder remains length-aware. No production rewrite is needed.

T-2837 source/test slice: `341c00384c74c2930bed923c2e5871ad03a2500e`.
Added permanent regression
`transformations::tests::base64_decode_nul_at_every_original_offset_and_arbitrary_suffix`
checks every NUL insertion boundary in the original encoded text, borrowed and
owned inputs, and every possible single-byte suffix behind valid/invalid
prefixes. Matching English/Chinese user docs explain success and full fallback.

### Author evidence (not independent verification)

Run from the repository root, without instrumentation or external traffic:

```sh
python3 verification/gaps/TRANSFORM-BASE64-NUL-001/reproduce.py /tmp/t2837-paired
cargo test -p modsec --lib base64_decode --locked
cargo test -p modsec --test phase1 base64 --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

All checks passed: five component tests, five phase1 tests, full workspace
regressions (including the first example), Clippy and formatting. Locked
Cargo dependencies and inherited compiler flags were retained; no dependency
or production/unsafe code changed. Coverage percentage was not measured here.
No newly added, modified or indirectly affected unsafe object was identified:
the only Rust change is a safe component test of the existing safe decoder.

The deterministic ordinary-fixture paired script authenticated all 836 archive
source/test/header files, the Appendix A archive digest, pkg-config and runtime
v3.0.17, native library hash/linkage, build config and inherited environment.
It reran the prior 20 component/40 transaction pairs, including the exact
original, then 525 boundary component/1,050 transaction pairs. All compared
bytes/lengths and chain/intervention outcomes agreed; unknown transformation
rejection and two deliberately corrupted-result controls also passed. These
are bounded author checks, not a formal random campaign, full UNIT run or
proof of general parity. No original fixture was modified.

Evidence artifacts:

- `bbafd218-fccf-46e7-9571-6ff2889f3026` — author raw inputs, expected boundary
  answers, native/Rust outputs, pristine manifest, environment and Cargo logs.
- `03808ca1-29fa-48af-b37c-65761f345975` — repeated paired evidence and locked
  affected component build in a fresh default scratch container. It checked out
  assigned main; only the test-bearing `transformations.rs` and reproduction
  script were overlaid. `overlaid-files.sha256` binds these exact files and
  Cargo.lock; production code is identical to main. Shared build cache was
  retained. This is a clean environment self-test, not an independent review.

Independent review/revalidation, merger decision and any Gap closure remain
pending. Existing held escapeSeqDecode scope and overall UNIT completion are
unchanged.
