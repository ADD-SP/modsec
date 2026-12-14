# FILES host metadata versus native multipart processing

- **Category:** compatibility / integration gap
- **Status:** open
- **Scope:** populated `FILES` / `FILES_NAMES` semantics and availability for host-supplied metadata; real CRS 920:108 and 922 execution
- **Found on:** `a97f6f792f2803549e3863039eaee1fba70d843d`
- **Evidence:** PR #188 discussion evidence 7713976338, 7713522813, and 7713588292; public Rust tests in `crates/modsec/tests/upload_metadata.rs`

The public native v3.0.17 probe established only that `FILES_COUNT` is rejected,
`&FILES` and `&FILES_NAMES` load and match zero when metadata is absent, and
`REQUEST_METHOD` reached rule execution as `HTTP/1.1`. It did not observe
populated native metadata, duplicate resolution, isolation, or phase timing.
Source evidence says multipart finalization populates FILES keyed by field name
with client filename and FILES_NAMES with field name, but this is not an
observable comparison. The public Rust API's borrowed host labels are available
from request construction (including phase 1); that is explicitly a host
integration behavior, not a claim of native multipart timing equivalence.

Intact CRS load-only probes stop before requested behavior: 920 first rejects
`chain` at physical source line 173; 922 first rejects the count target at
physical source line 31. These are loader diagnostics, not runtime results.
No CRS transactions, multipart processing, upload traffic, or filesystem
access were performed. Revisit with supported general integration and safe
observable native evidence; do not infer compatibility from these tests.
