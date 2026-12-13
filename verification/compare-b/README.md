# compare-b: batch lexer semantic comparator

Standalone, dependency-free Rust 2024 verification CLI for comparing two normalized lexer observation batches. This is infrastructure scaffolding, not a formal compatibility result and not an official ModSecurity oracle. It performs exact comparisons of the supplied semantic categories, bytes, order, byte offsets, line/column positions, and ordered diagnostic records; it does not interpret or normalize token names.

## Input contract

Each UTF-8 file is a sequence of tab-separated records, one per line. Blank lines and lines beginning with `#` are ignored. A batch must contain at least one case; empty and comments-only files are rejected. Start each uniquely named case with `case<TAB>ID<TAB>STATE`, where STATE is `complete`, `incomplete`, or `fault`. Add ordered token records `token<TAB>CATEGORY<TAB>HEX_BYTES<TAB>START<TAB>END<TAB>LINE<TAB>COLUMN`, and diagnostic records with `diag` in place of `token`. Byte fields are ASCII hexadecimal (empty means zero bytes); offsets are zero-based, half-open byte offsets into the original source; line and column are positive one-based values. Emit records in observation order. Diagnostics are compared in order, including category, byte payload, and location. There is no escaping ambiguity in categories/IDs: tabs and newlines are not supported in those fields.

Both sides must use the same explicit semantic category and position convention. A missing case or any unequal semantic field is a difference (exit 1). If either side marks a case incomplete or faulted, the case is reported as INDETERMINATE rather than equal/different (exit 2 unless another case differs). Malformed input and I/O errors exit 65; usage errors exit 64. Successful equality exits 0. Use `compare-b LEFT RIGHT [EVIDENCE_DIR]`; when requested, the exact original files are copied to `left.observation` and `right.observation` before comparison.

## Limitations

No adapters for reference or Rust lexer outputs are included yet; callers must normalize independently. The tool does not validate offsets against source text because source bytes are intentionally carried by each producer rather than duplicated here. It cannot establish observation instrumentation neutrality, compatibility outside supplied cases, or formal correctness. Evidence copies preserve original normalized observation files but do not include source/config/build provenance; record those separately. Incomplete/fault is deliberately not treated as a semantic mismatch.

## Development

Run `cargo test --manifest-path verification/compare-b/Cargo.toml`. Tests exercise binary bytes and locations, malformed/duplicate input, semantic differences, and incomplete status handling.
