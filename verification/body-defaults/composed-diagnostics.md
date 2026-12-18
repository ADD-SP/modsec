# Retained composed native diagnostics

This supplements the bounded functional evidence for PR #1356; it is not an
independent Safety conclusion. Production code and dependencies are unchanged.

## Legal caller and scope

`crates/modsec/tests/request_body_contracts/native_composition.rs` contains
`omitted_overflow_live_header_geo_shared_and_transferred`. Four workers share
immutable compiled rules/database. Each worker creates eight transactions with
live borrowed header/body storage, alternating exact-limit and omitted-action
one-byte-over-limit bodies. A separate numeric-address header ensures overflow
still reaches a **successful** GEO lookup (Recife), as well as ordinary misses.
Each transaction moves to a scoped child thread for phase two, phase three and
logging. Assertions check GEO field consumption and both detector rule outcomes.
A start barrier and alternating yields vary overlap; all children join before
borrowed storage/rules drop. No concurrent close while borrowed is attempted.

`geo_copied_fields_survive_owner_drop_on_destination_thread` transfers the actual
GeoDatabase owner, looks up fields, drops that owner on the worker, reads the
returned owned fields there and transfers those fields back for another read.
Existing owner-transfer/shared-lookup tests remain, grouped in the same target.
All calls use safe public APIs, with no additional unsafe caller obligations.
The fixture is the existing local geo-city.mmdb; there is no network traffic.

## Commands

Normal first check (five real tests selected):

```sh
cargo test -p modsec --test request_body_contracts native_composition --locked
```

For explicitly requested diagnostics, use an isolated target directory; do not
replace the warmed normal target or change upstream sources. Append specialized
flags to inherited Cargo settings (including inherited deny-warnings):

```sh
CARGO_TARGET_DIR=/tmp/t2815-rust-asan \
CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="$CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS -Zsanitizer=address -Cforce-frame-pointers=yes" \
CFLAGS="${CFLAGS:-} -fsanitize=address -fno-omit-frame-pointer" \
ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 \
cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu \
  -p modsec --test request_body_contracts native_composition --locked
```

This instruments Rust (including rebuilt standard library), project C bridge and
vendored detector C through cc's CFLAGS. The system libmaxminddb remains
**uninstrumented** until an untouched offline source archive is available. PCRE2
is also system-linked unless the build log establishes otherwise. ASan alone
cannot establish data-race freedom or all backend record/error-path correctness.
No assertion is disabled under sanitizer execution. Record failures rather than
counting compilation success as execution. Raw logs, exact revision/toolchains,
linked-library versions and outcomes will accompany the execution report.

## Dependency contract boundary

The project wrapper's internal native obligations are documented in
`crates/modsec/src/geo.rs` and implemented by `geo_abi.c`: unique successful-open
owner, immutable live handle during lookup, synchronous stack output, returned
UTF8_STRING pointer/extent into the mapping copied before close. These are
implementation obligations, not added safe-caller preconditions. `Send` and
`Sync` further rely on the backend and allocator's thread contract. Existing
public report #1356 comment 7834649519 cites libmaxminddb 1.12.2's documented
thread safety conditional on thread-safe malloc/free. Rechecking the original
public distribution documentation locally is pending the offline archive; that
citation is not a new independent contract verification.

No direct/transitive/build/dev dependency version or lock delta. No directly
changed unsafe object. Indirect inventory is still detector wrappers/FFI,
GeoDatabase open/lookup/returned-slice/Drop/Send/Sync and their native bridge
functions. These tests do not certify exhaustive inputs, allocator failures,
arbitrary database records, all interleavings or absence of races. The independent
per-object §6.4 assessment and merger gate remain open.
