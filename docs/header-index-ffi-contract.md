# Header-index helper: build and pointer contract

This note documents the private Rust/C++ boundary used to reproduce native
header ordering. It is not a public ABI, a substitute for §6.4 evidence, or a
claim that every supported target has been independently validated.

## Build and type correspondence

`crates/modsec/build.rs` compiles `header_index_order.cpp` as C++17 using the
`cc` build dependency. The helper links the host C++ standard library and does
not link libmodsecurity. `modsec_header_indices` has C linkage on both sides.
Its Rust parameters are `*const *const u8`, `*const usize`, `usize`, and
`*mut usize`, returning signed `i32`; the C++ declaration is the corresponding
byte-pointer array, `const std::size_t*`, `std::size_t`, `std::size_t*`, and
signed `int`. Rust `usize` corresponds to target `size_t`; this is a target ABI
assumption, not a cross-architecture assertion. The checked host build used
Linux x86-64 (64-bit pointers and `size_t`). The build script does not pin a
compiler version or cross-target ABI. Reproduce the normal build with
`cargo build -p modsec --locked`; inspect build configuration with
`cargo metadata --no-deps --format-version 1` and the target compiler/build
output. Those commands compile/link the helper but do not call its private
entry point as an ABI test. On this checkout, `cargo build -p modsec --locked`
passed; `c++ -std=c++17 -fsyntax-only crates/modsec/header_index_order.cpp`
passed; and a no-call Rust signature type check using
`rustc --edition=2024 --emit=metadata` passed for the pointer/`usize`/`i32`
function type (also checked against `std::ffi::c_int`). These compile-only
checks used rustc 1.100.1 and Debian C++ 14.2.0 on
`x86_64-unknown-linux-gnu`. They do not establish runtime ABI compatibility.

## Call contract and status

For `count > 0`, `names` and `lengths` each designate initialized, aligned,
readable arrays of `count` elements; `output` designates aligned writable
storage for `count` `usize` elements. Every `names[i]` is non-null and points
to at least `lengths[i]` readable, initialized bytes. This remains true when
the length is zero: C++ constructs `std::string(pointer, length)`, so callers
must provide a valid backing address for the zero-length range, not assume
that a dangling empty-slice sentinel is accepted. The safe Rust wrapper uses
a live static byte for an empty name. Empty names are not NUL-terminated
strings; the explicit length controls the byte range.

For `count == 0`, the implementation performs no array-element access. The
current Rust wrapper still supplies its ordinary vector pointers. This
no-access behavior is source-derived and does not make null pointers a general
contract for any other implementation or future version.

Input arrays and each named byte range remain live and unmodified for the
entire synchronous call. Output storage is writable and does not overlap the
input arrays or any name bytes. No pointers are retained after return. C++
fully initializes `count` output entries before returning status `1`; on any
other status callers must disregard every output entry, including entries
possibly written before an exception. C++ catches standard and non-standard
exceptions inside the `noexcept` function and returns `0`; no C++ exception or
Rust panic is permitted to unwind across this C boundary. The safe wrapper
accepts results only for status `1` and when every returned index is below
`names.len()`, otherwise it falls back to its ordinary ordering path.

The implementation has no separately documented maximum count or byte length.
Counts and lengths use `usize`/`size_t`; callers must be able to represent
them and provide actual storage for the advertised extents. Allocation failure
inside the C++ helper is caught and reported as failure. This does not promise
recovery from Rust-side allocation failure while preparing vectors.

## Evidence boundary

The contract above is based on the checked-in Rust declaration/wrapper,
`build.rs`, and C++ implementation, plus normal host compilation and ordinary
safe-API execution reported on PR #962. No direct private-ABI call, forced
exception, invalid pointer, sanitizer run, or Miri execution through C++ is
claimed. In particular, compilation is not an independent proof of ABI
compatibility, and ordinary success does not verify the failure path. Current
per-object §6.4 independent evidence remains required for the wrapper's unsafe
call, its foreign declaration, and the C++ helper; this note does not clear
those objects.
