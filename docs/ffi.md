# FFI boundary

## XML body thread model

`XmlBody` owns a libxml2 document and is intentionally neither `Send` nor
`Sync`. Keep each parsed body on the thread that created it. The project does
not rely on an undocumented libxml2 guarantee that documents can be migrated
between threads. Applications may parse and use independent bodies
concurrently, one per worker thread. `Engine` and `Ruleset` remain `Send + Sync`,
and `Transaction` remains `Send`; transactions retain input bytes rather than
a native XML parser/document.

The wrapper uses opaque document pointers and frees each document exactly once.
XPath contexts and results are scoped to a query and released before it
returns. XML parsing disables network entity loading. No Rust `unsafe impl`
asserts cross-thread safety for the native document.

## YAJL JSON parser

The JSON wrapper requires a linkable YAJL 2.1-compatible library. It allocates a
native parser with the static callback table. Rust callback state is owned by
`JsonBody` and temporarily installed in thread-local storage only during each
synchronous parse/completion call; native code retains no pointer to Rust
state. Parser configuration
disables comments. Input is borrowed only for the duration of `yajl_parse`;
zero-length calls still invoke YAJL with a non-null address and length zero.
YAJL error buffers are treated as native-owned NUL-terminated strings and
released with `yajl_free_error`. A null handle or rejected configuration is
reported as an error; this does not promise recovery from process-wide OOM or
guarantee diagnostic text. Previously emitted arguments remain available when
parsing fails. The parser must not be used after completion.

Callback panics are caught and mark the current session failed; subsequent
callbacks fail closed, and the owner is restored when the session ends. The
original panic payload is dropped inside a second `catch_unwind`, so ordinary
payloads are reclaimed without allowing a hostile destructor panic to cross
the C boundary. If that destructor panics too, only the resulting second
panic payload is forgotten: invoking another untrusted destructor would risk
a third unwind at the FFI boundary. This exceptional case intentionally
prefers containment over reclaiming that payload.

YAJL 2.1's public allocator callback contract consists of malloc/realloc/free
callbacks plus an opaque context. This wrapper supplies matching libc callbacks:
Rust's `std::alloc::realloc` cannot be used because YAJL does not provide the
old allocation layout. Zero-byte malloc is normalized to one byte; zero-byte
realloc preserves a non-null allocation (or allocates one byte for null). The
callbacks abort on actual libc allocation failure because YAJL 2.1 dereferences
the initial allocation without checking for null. This is not an error-recovery
claim; malformed input remains an ordinary parser error. FFI unsafe inventory:
the allocator callbacks, JSON event callbacks, and `JsonBody` native calls in
`crates/modsec/src/json_body.rs`; the XML native boundary is in
`crates/modsec/src/xml_body.rs`. Every object requires the dedicated §2.2
review; this note is not a substitute for it.
