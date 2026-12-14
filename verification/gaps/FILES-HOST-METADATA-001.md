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

## Follow-up: public selectors and integration boundary

The Rust implementation intentionally exposes only borrowed labels supplied by
its caller. `FILES` resolves client filenames keyed by field name;
`FILES_NAMES` resolves field names. `&FILES` / `&FILES_NAMES` count selector
results; `FILES_COUNT` is not a supported spelling and native v3.0.17 rejects
it. Public tests cover duplicate labels, byte preservation, keyed selection,
phase-1 host availability, and transaction isolation, but these are engine
self-tests, not native parity evidence. No upload bytes or filesystem objects
are involved. Multipart per-part header parsing remains outside this scope
(T-258).

The native observation also found C++ `REQUEST_METHOD` as `HTTP/1.1`; the
`processURI` argument order is URI, method, version. That corrects an earlier
misreading of the probe and does not establish upload-metadata phase behavior.
CRS 920:108 and 922 remain an integration Gap because their intact rules stop
at unsupported `chain` / count syntax during loading, before target execution.
