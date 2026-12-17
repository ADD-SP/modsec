# Collection order model

The engine uses an independently authored, safe Rust model for the physical
occurrence projection formerly delegated to a C++ unordered multimap. Its
compatibility target is measured GNU libstdc++ 14.2 on x86_64; neither the C++
standard nor this model promises ordering compatibility with other libraries.
GNU policy constants were numerically observed with a standalone policy probe;
no GNU source implementation or prime table was copied. The source observations
and bounded comparison data are retained in design artifact
`a2b801c0-19ef-4829-a19e-e937706fdeb6` and experiment artifact
`986dff46-a508-43ff-ac46-80f7e714af05`.

Names are byte strings. Hashing sums ASCII-folded unsigned bytes with wrapping
`u64` arithmetic, then reduces that fixed-width hash modulo the selected bucket
count; bucket identifiers and policy thresholds also remain `u64`. This avoids
changing the selected policy with Rust target pointer width. A checked sum of
logical input-name byte lengths rejects arithmetic overflow before allocation.
Equality is bytewise ASCII-insensitive. Physical occurrences
are never deduplicated or detached from their original spelling/value. A linked
occurrence order is indexed by `BTreeMap` for equality keys and buckets, so
colliding additive hashes do not cause linear bucket scans. Rehashing relinks
existing indices and final reverse traversal emits the projection. Storage is
O(total name bytes + occurrence count); map operations are O(log n) comparisons
per occurrence (with byte comparison cost), and geometric growth bounds total
rehash traversal to O(n) amortized. Valid empty input returns an empty order.

The observed growth sequence starts with reserve(10)'s 11 buckets and grows at
load factor one. It is selected as a fixed model policy on supported 32/64-bit
Rust targets; the 32-bit GNU reference was unavailable, so parity with GNU
32-bit is not asserted. Indices are checked when converted to the fixed-width
policy count, and an unrepresentable count returns unavailable rather than an
invented order. No target-specific Rust implementation has been measured
against another GNU release.

The previous CXX bridge was removed by this A2 change: the former project-authored
objects `header_bridge::ffi::header_indices`, generated CXX borrowed-slice/owned-
vector boundary and decoder, and native `header_indices` no longer exist in the
production tree. Audit header serialization and rule-facing header projections
now share `collection_order::indices`; there is no parallel ordering model.
Changed safe-Rust reachability includes metadata projection and retained logdata
(`evaluate::plural_metadata_match`, `native_ordered_matches`), response-pattern
ordering (`native_order_indices`), slash candidate ordering, request/header name
projection, header target updates/macros, and audit serialization
(`native_header_order`). This records the changed boundary and indirect consumers,
not independent §6.4 Safety evidence. No unsafe code or FFI is added; other
engine FFI boundaries were not modified.

On checkpoint `f4ba83c1e5493adf6521e235c3a7d7ebd6845016`, the bounded experiment
artifact `986dff46-a508-43ff-ac46-80f7e714af05` (SHA-256
`9abfc53bc628c0f5ae8c224195b3e4a2ef64803c92655fe6e03b89f907c39e96`) was rerun
against the committed model source (SHA-256
`51718812d75f3a01017d6a96bd580f160bc5ad5b823ac53cb39c5ef010ff2f71`). A small
standalone driver compiled that source with `rustc --edition=2024 -D warnings`,
ran all 552 retained input rows, and `cmp` matched the complete ordered outputs
against both retained indexed-model and standalone GNU reference outputs. This
reuses the experiment's fixed input/reference data; it is bounded evidence, not
new native measurements or proof of complete parity.

Checks on `f4ba83c1e5493adf6521e235c3a7d7ebd6845016`: `cargo test --workspace
--locked`; `cargo test -p modsec --lib --locked` (289 passed); grouped
`request_fields` (148), `early_response_headers` (90), `request_count` (162),
`target_update` (113), and `phase1 three_independent_transactions` (1); locked
`cargo build -p modsec`; locked `cargo clippy -p modsec --all-targets -- -D
warnings`; and `cargo +nightly fmt --all -- --check` all passed. Evidence is
limited to the measured x86_64 GNU 14.2 reference rows and tested Rust paths.
Current-head independent code review and §6.4 Safety assessment remain required.
