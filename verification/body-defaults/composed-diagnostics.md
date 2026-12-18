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
**uninstrumented** in this initial command. The follow-up below links an ASan
libmaxminddb build from an untouched source archive. PCRE2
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
thread safety conditional on thread-safe malloc/free. That citation is not a new independent contract verification; the follow-up
archive/build evidence below is diagnostic evidence, not Safety clearance.

No direct/transitive/build/dev dependency version or lock delta. No directly
changed unsafe object. Indirect inventory is still detector wrappers/FFI,
GeoDatabase open/lookup/returned-slice/Drop/Send/Sync and their native bridge
functions. These tests do not certify exhaustive inputs, allocator failures,
arbitrary database records, all interleavings or absence of races. The independent
per-object §6.4 assessment and merger gate remain open.

## Follow-up native composition results

Job `job-0000000000004964` ran at
`680b335baf369033c056c59b8f5a94af8c41c163`. Raw commands and all build, linkage,
runtime-control and execution logs are retained in artifact
`b25dd23c-3090-483e-9818-32c660ef967c` (SHA-256
`af5d4518745c340037b73c78233a6892053505ef4d244140ee04251a5e838c13`).
The submitted script is also retained as artifact
`7a4c50c7-2d3f-4210-8806-bac72cabbf29`.

The libmaxminddb 1.12.2 source archive (artifact
`3877be45-5df6-4ec5-bab2-e59d675fce3f`) was verified against SHA-256
`1bfbf8efba3ed6462e04e225906ad5ce5fe958aa3d626a1235b2a2253d600743`.
No source patch was applied. Configure selected static-only builds; make used
`-O1 -g -fsanitize=address -fno-omit-frame-pointer` (and separately `thread`).
The preceding Cargo command added `-Lnative=<isolated-prefix>/lib` and `-vv`,
with each sanitizer substituted consistently. `nm` found the native sanitizer
references in each archive, and `nm`/`ldd` confirmed MMDB_open, MMDB_lookup_string
and MMDB_close defined inside the test executable with no shared libmaxminddb.
PCRE2 remains the system shared library, not sanitizer-instrumented.

**ASan:** native build exit 0; composed test command exit 0; all five
`native_composition` tests passed, none ignored, 71 filtered, no diagnostic.
This includes composed Rust/std, project bridge/detector C and the selected
libmaxminddb C build, not just a separate native-only harness.

**TSan:** native build and Rust test compilation succeeded, but test execution
exited 66 before the harness ran: incompatible memory layout and inability to
disable ASLR. A standalone inert C program (`int main(void) { return 0; }`)
compiled with `cc -fsanitize=thread` also exited 66 with unexpected memory
mapping. Thus no TSan test execution or race-freedom conclusion is claimed.
The earlier configure-with-TSan attempt failed its executable check; separating
configure from sanitizer compilation exposed this runtime limitation. No system
ASLR/security setting was changed. The job's outer exit 0 means logs were
collected, not that the TSan check passed.

Arbitrary backend records/error paths and exhaustive scheduling remain outside
these bounded tests. Independent Safety must assess the per-object obligations
and retained limitations; no self-clearance or Gap closure is implied.
