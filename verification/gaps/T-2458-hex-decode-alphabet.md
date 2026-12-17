# HexDecode alphabet conversion: T-2458

- **Category/status:** semantic difference; implementation submitted, pending independent native/Rust re-verification. Do not close until the recorded input is independently rerun and permanent regressions pass.
- **Scope:** ordinary scalar `t:hexDecode` byte conversion only. No FFI, unsafe code, dependencies, network traffic, request payloads, security probes, or input-specific production behavior.
- **Discovery baseline:** Rust source revision `b89299cfadfd5285fc33b4433b5ee2bbbef4adfd`; official case source SHA-256 `2e647181041d49cdea72a2cb8fc1b4930f47fbba9743b74bc4a318a6ab687462`; case SHA-256 `9b645349f86c19aa2d9ac5d2495c562bffc518a51f77b31ab394065ca1a94ffb`. The original official vector is `transformations/hexDecode.json`, zero-based ordinal 3, `input="01234567890a0z01234567890a"`, `output="\x01#Eg\x89\x0a#\x01#Eg\x89\x0a"` (source `ret` is not part of the Rust output assertion).
- **Recorded paired observation:** effective input bytes `303132333435363738393061307a303132333435363738393061`; official expected and native output `01234567890a2301234567890a`; Rust output before fix `01234567890a0001234567890a`. Native assertion passed; Rust assertion failed. The output byte for the pair `0z` is `0x23` (`#`), not zero. Evidence is `run/followup/new-differences.jsonl` and `run/followup/REPORT.md` within artifact `331153c9-592c-4865-b101-c42790cdd0f4` (SHA-256 `174a7906356d6a29c6920b915f6a9a3539f42bf92a15e2c803db5bcc4f238de3`). The execution report identifies the pinned source and local ordinary functional-test method; its original evidence has not been rerun as part of this author change.
- **Root cause:** Rust previously normalized every non-hex byte to zero. Unmodified v3.0.17 `src/actions/transformations/hex_decode.cc` calls `utils::string::x2c`; `src/utils/string.h` implements each nibble as `c >= 'A' ? ((c & 0xdf) - 'A') + 10 : c - '0'` without alphabet validation. Consequently the historical byte-arithmetic result for out-of-alphabet bytes is observable.
- **Fix/permanent regression:** `crates/modsec/src/transformations.rs::hex_digit` now mirrors that general byte formula with explicit `u8` wrapping, and the transformation unit test retains valid hex, the existing odd-length and malformed-byte behavior checks, plus the recorded original vector. `4x` now yields `0x61` under the upstream arithmetic; valid hex vectors remain unchanged. No fixture string, test ID, file name, or expected-output special case exists in production code.
- **Author reproduction command:** `cargo test -p modsec --lib transformations::tests::byte_conversion_transformations_cover_known_answers_and_invalid_hex --locked` (workspace task checkout; result: 1 passed). This exercises the exact recorded input through the production transformation. It is not a new native run or independent verification.
- **Limits:** only the recorded ordinary malformed pair, valid hex, and existing local cases are covered here. This is not a claim about every byte value or every transformation context, and the independent post-fix native comparison is pending. The prior evidence marked this case blocked under a conservative self-imposed admission rule; Driver's T-2458 scope decision explicitly authorizes this benign plain-ASCII vector and clarifies that this was not a platform prohibition.

## Author validation ledger

All commands below ran in the assigned workspace and inherited Cargo configuration (including the development image's GNU `-D warnings` flags); no clean or target-directory reset was used.

| Revision | Command | Scope/configuration | Outcome |
|---|---|---|---|
| `60b1e44fd45e2ad2db47941aa44afa64974c1482` | `cargo test -p modsec --lib transformations::tests::byte_conversion_transformations_cover_known_answers_and_invalid_hex --locked` | Targeted transformation unit regression | Passed, 1 test. |
| `60b1e44fd45e2ad2db47941aa44afa64974c1482` | `cargo test -p modsec --lib --locked` | Complete modsec library unit target | Passed, 288 tests. |
| `60b1e44fd45e2ad2db47941aa44afa64974c1482` | `cargo test -p modsec --test phase1 three_independent_transactions --locked` | Existing §2.1 GET/POST/GET transaction regression, ID 1001 and 403 | Passed, 1 test. |
| `60b1e44fd45e2ad2db47941aa44afa64974c1482` | `cargo check -p modsec --all-targets --locked` | Locked all-target package build/check; inherited GNU warnings-as-errors setting | Passed. |
| `60b1e44fd45e2ad2db47941aa44afa64974c1482` | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | All targets in affected package | Passed. |
| `60b1e44fd45e2ad2db47941aa44afa64974c1482` | `cargo +nightly fmt --all -- --check` | Initial formatting check | Failed only on formatting of the new assertion; fixed immediately. |
| `dd91180ed7767d6625dab737f1c322b9b803c145` | `cargo +nightly fmt --all -- --check` | Final formatted head | Passed. |
| `3cb41ca08339cd2c3fd86e5b811d12b8f0e7a12a` | `cargo test -p modsec --lib transformations::tests::byte_conversion_transformations_cover_known_answers_and_invalid_hex --locked` | Reconfirmed targeted regression at evidence-ledger head | Passed, 1 test. |

The formatting-only commit did not alter executable code; the targeted and package tests, locked check and Clippy passed on the directly preceding implementation commit. Independent review/reproduction remains required before closure.
