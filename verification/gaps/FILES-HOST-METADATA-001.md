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

Updated intact public-loader probes after integrating #92: standalone 920 now
passes the former `chain` barrier, but rejects the file at physical source line
173 with `rule requires phase:1 and pass or deny`. With intact setup included,
920 advances to physical line 217 and rejects `&MULTIPART_PART_HEADERS` as an
unsupported count target. This is the assigned phase-1 split of 922:31 to
T-283 (#204), not a broader claim that 920 loads. Standalone 922 and setup+922
both reject at physical source line 31 with `unsupported count target`.
The intact setup-plus-rules glob still first fails in
`REQUEST-901-INITIALIZATION.conf` line 451 (`only literal initcol:ip=... is
supported`); intact `RESPONSE-980-CORRELATION.conf` and
`REQUEST-911-METHOD-ENFORCEMENT.conf` load in the targeted probe. These are
loader observations, not target-rule runtime results.
No CRS transactions, multipart processing, upload traffic, or file I/O were
performed. The public Rust metadata tests prove the host-supplied borrowed-label
behavior only; they do not establish populated native behavior. Native public
metadata injection is unavailable (PR #188 discussion evidence 7714471071), so
no native metadata claim is made. Revisit with supported general integration
and safe observable native evidence; do not infer compatibility from these
tests.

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
CRS 920:108 and 922 remain an integration Gap: intact rules stop during
loading, before target execution. The present 922:31 multipart-header count
target is tracked separately by T-283 (#204); no broader 920 compatibility or
CRS execution claim is made.
