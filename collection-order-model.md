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
`usize` arithmetic; equality is bytewise ASCII-insensitive. Physical occurrences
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

The previous CXX bridge has been removed. The affected native boundary objects
were `header_bridge::ffi::header_indices`, generated CXX borrowed-slice/owned-
vector conversion, its result decoder, and native `header_indices`. The common
`collection_indices` backend is used by metadata projection, retained logdata,
response pattern ordering, slash candidate ordering, request/header name
projection, and header target update/macro consumers. This is a reachability
inventory, not §6.4 independent Safety evidence. Other engine FFI boundaries
were not modified by this change.

Initial implementation verification at checkpoint `d611f2c39056dd37b000ed2ed6c68b4b15c37c54`:
`cargo test -p modsec --lib` (286 passed) and `cargo check -p modsec --locked`
(passed). Subsequent policy boundary/collision regressions are being added;
they do not establish complete behavioral equivalence. Independent review and
§6.4 Safety review remain required.
