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
native parser with the static callback table and a stable, boxed Rust callback
state; the state remains alive until after `yajl_free`. Parser configuration
disables comments. Input is borrowed only for the duration of `yajl_parse`;
zero-length calls still invoke YAJL with a non-null address and length zero.
YAJL error buffers are treated as native-owned NUL-terminated strings and
released with `yajl_free_error`. Allocation/configuration failures are
reported as errors; this does not promise recovery from process-wide OOM or
guarantee diagnostic text. Previously emitted arguments remain available when
parsing fails. The parser must not be used after completion.
