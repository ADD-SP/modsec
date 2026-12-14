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
