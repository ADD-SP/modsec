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
load factor one. The recorded chain supports the measured 64-bit reference. The
32-bit observation was unavailable, so parity with GNU 32-bit is not asserted;
the Rust implementation uses checked conversion and reports unavailable rather
than inventing an order if its policy cannot be represented. No target-specific
Rust implementation has been measured against another GNU release.

The previous CXX bridge has been removed. Audit header serialization now uses
the same `collection_order::indices` backend as rule-facing header projections;
there is no longer a size-limited parallel ordering approximation. The affected native boundary objects
were `header_bridge::ffi::header_indices`, generated CXX borrowed-slice/owned-
vector conversion, its result decoder, and native `header_indices`. The common
`collection_indices` backend is used by metadata projection, retained logdata,
response pattern ordering, slash candidate ordering, request/header name
projection, and header target update/macro consumers. This is a reachability
inventory, not §6.4 independent Safety evidence. Other engine FFI boundaries
were not modified by this change.

At final implementation checkpoint `faeb4d411b4a78b46bfb91368ac22dce750a6057`,
the following passed: `cargo test --workspace --locked`,
`cargo test -p modsec --test request_fields --locked` (148 passed),
`cargo test -p modsec --test early_response_headers --locked` (90 passed),
`cargo test -p modsec --test request_count --locked` (162 passed),
`cargo test -p modsec --test target_update --locked` (113 passed),
`cargo test -p modsec --test phase1 --locked three_independent_transactions`
(1 passed), `cargo build --locked -p modsec`,
`cargo clippy --locked -p modsec --all-targets -- -D warnings`, and
`cargo +nightly fmt --all -- --check`. The library target had 286 tests pass
before the two added model tests; the model test filter then passed both tests.
These tests do not establish complete ordering equivalence. The modeled policy
still requires a full independent measured sequence comparison, and independent
code review and §6.4 Safety review remain required.
