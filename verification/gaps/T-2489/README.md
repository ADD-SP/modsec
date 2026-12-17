# Ordinary character-reference byte comparison (T-2489)

## Scope and result

At original fork `cf79ced3b9015d8bc4369a1570d68e728172d300`, 7 of 25 ordinary fruit-label transformation outputs differ from the unchanged installed ModSecurity 3.0.17. All 25 agree after the fix (see raw `native.txt`, `rust-before.txt`, `rust-after.txt`). This is bounded evidence, not complete htmlEntityDecode compatibility. Each TSV row is `id<TAB>input<TAB>expected`; the file is byte-oriented Latin-1 (one NBSP expected byte), not UTF-8. No normalization is applied to observed output bytes.

`native.cpp` calls the released `Transformation::instantiate` / `transform` public API, prints the runtime version, native change flag, output width, and full hex. It uses no transaction or policy predicate. The permanent Rust test calls public `apply_transformations`, asserts exact bytes for each case, and prints comparable width/hex and a byte-change count. Native: 25 cases, 16 changes, 0 expectation mismatches. Original Rust: 25 cases, 10 changes, 7 mismatches. Corrected Rust: 25 cases, 16 changes, 0 mismatches.

The existing 44 names agree with the released source table (full name, ASCII-case-insensitive). Ordinary period, comma, plus and NBSP examples are exercised. Supported names are not expanded. Unknown complete tokens stay literal. Semicolons are optional after a recognized name or a numeric digit run. Numeric references produce a single byte, not UTF-8. Digit accumulation follows positive `strtol` saturation at the platform's C `LONG_MAX`, then unsigned-byte narrowing. The matrix covers ordinary letter outputs 80 and 336 (decimal), 0x50 and 0x150 (hex); long-range saturation and other platforms are source-derived and not independently tested here.

No markup, detector checks, filter behavior, official fixture execution, network traffic, instrumentation, or security probing is included. Earlier UNIT-TRANSFORM rows remain unclosed. There are no new dependencies or public API changes. All changed production code is safe Rust. No direct or indirect project-written FFI/unsafe object or contract is affected: this standalone transformation's byte-slice/Cow contract and callers remain unchanged; `std::ffi::c_long` is only an integer alias, not an FFI call.

## Reproduction

From the repository root, using inherited Cargo configuration:

```sh
bash verification/gaps/T-2489/environment.sh
g++ -std=c++17 -I/opt/modsecurity-3.0.17 verification/gaps/T-2489/native.cpp -o /tmp/t2489-native $(pkg-config --cflags --libs modsecurity)
/tmp/t2489-native verification/gaps/T-2489/cases.tsv
cargo test -p modsec --test phase1 ordinary_fruit_character_reference_bytes --locked -- --nocapture
```

`environment.txt` records tool versions, reference library/archive hashes and matching source/header hashes from the original archive. The archive SHA-256 matches Appendix A. No reference source modification or instrumentation is used. Baseline was obtained by adding only the public-API test to the original revision. Post-fix observations were obtained with the source change in this increment. Build/test/format/Clippy evidence is tracked separately on the published revision, not inferred from this matrix.
