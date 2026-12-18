# Public native composition fixture

The `native_composition` module in the existing request-body test harness uses
only safe public APIs and the unchanged synthetic Geo fixture. It exercises:
GeoDatabase ownership transfer, worker open/lookup/drop, shared concurrent
lookups (8 workers, 64 iterations), misses and open errors; shared rules with
Reject/ProcessPartial exact/over-limit submission; moving a submitted borrowed
transaction to a worker; phase-2 empty/prefix GEO and both detector calls plus
phase-3 GEO/TX/detector consumption and transaction destruction.

Reproduce normal checks with
`cargo test -p modsec --test request_body_contracts native_composition --locked --offline`.
`run.sh` compiles both native bridges and vendored detector C with ASan+UBSan,
links them into this Rust test executable, records archive/executable symbols
and executes these tests. A separate target is necessary for instrumentation;
inherited Rust flags are preserved. It captures only allowlisted build metadata.

This is implementation-supplied evidence, not an independent Safety conclusion.
Rust itself and the system libmaxminddb are not sanitizer-instrumented. TSan,
Miri, exhaustive schedules, native allocation failures and every other input
remain HELD. Only ordinary numeric synthetic IP and inert detector-negative
bytes are used; this is not a detector-recognition or exploit fixture.
