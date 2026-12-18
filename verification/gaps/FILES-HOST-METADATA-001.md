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

### Revised #188 finding: absent-count selector comparison

The requested native check was performed against the installed
`pkg-config` ModSecurity 3.0.17 library. It used one rule at a time and an
ordinary synthetic `GET /` with HTTP/1.1, no request headers, and no body:

```apache
SecRuleEngine On
SecRule &FILES_NAMES "@eq 0" "id:9310,phase:1,deny,status:403"
```

and the same rule with `@eq 1` and ID 9311. The runner was the existing
public-API `verification/reference-regression/smoke.cpp`, compiled with:

```sh
g++ -std=c++17 verification/reference-regression/smoke.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner
```

The framed input supplied those rules and request values, zero header and body
chunk counts, response status 200, and zero response headers/body chunks. The
runner's documented hex-line frame format was used; no network listener or
target was involved. For `@eq 0`, public output was
`request_headers 1 1 403` (phase returned 1, intervention present, status 403);
the public debug log reported target value `"0"` and `Rule returned 1`. For
`@eq 1`, output was `request_headers 1 0 0`, and debug reported target value
`"0"` and `Rule returned 0`. Native v3.0.17 therefore accepts this count
selector, counts zero when metadata is absent, and distinguishes zero from a
nonzero comparison. This revises #188's earlier statement that only `&FILES`
count works. It says nothing about populated native metadata or multipart.

Rust public regression command:

```sh
cargo test --locked -p modsec --test upload_metadata \
  files_names_count_supports_absent_and_duplicate_host_metadata -- --exact
```

Result: 1 passed. That test loads `&FILES_NAMES "@eq 2"` and observes
`Continue` for absent labels on GET, then `Deny { status: 403, rule_id: 9115 }`
for two duplicate host-supplied labels. It is a host metadata integration
test, not a native populated-metadata comparison. The existing Rust test does
not cover the native `@eq 0`/`@eq 1` pair; that pair above is native-only
evidence. No upload, multipart, file, or live traffic was used.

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

## Follow-up: paired in-memory multipart FILES_SIZES labels

Native v3.0.17's installed regression fixture confirms the `FILES_SIZES`
variable and keyed `FILES_SIZES:filedata` target are supported:

```sh
cd /opt/modsecurity-3.0.17/test
./.libs/regression_tests test-cases/regression/variable-FILES_SIZES.json
```

Result: 1 regression passed. The fixture reports the keyed value `38` and
uses an ordinary synthetic multipart request; it performs no filesystem read
or write. The native parser grammar additionally recognizes bare, keyed and
regex-keyed forms (`seclang-parser.yy`, `VARIABLE_FILES_SIZES`).

This change retains `(field-name, content-byte-length)` together for each
in-memory multipart part identified as a file part and resolves bare and
ordinary keyed `FILES_SIZES` from these pairs only. Duplicate labels retain
occurrence order; a zero-byte part yields `0`, while absent multipart parsing
resolves an empty collection. It does not pair caller-supplied host labels with
native size slices, infer values from `FILES`/`FILES_NAMES`, implement regex
selection, or alter existing `FILES`, `FILES_NAMES` or `FILES_COMBINED_SIZE`
behavior. Rust regression evidence and limits belong to the task PR; native
fixture success is not evidence for those Rust behaviors. No file paths,
upload tools, or traffic were used.

## FILES_SIZES multipart label projection (T-549)

- **Category:** compatibility / supported-target behavior
- **Status:** implemented; bounded scope, not a full parity claim
- **Scope:** bare and ordinary keyed `FILES_SIZES` for in-memory parsed file
  parts; no regex selector, host-label pairing, or disk-backed behavior
- **Found on:** `126b32fa6bcf11f76464c36180b7592b8d7923d1`
- **Evidence:** PR #331; Rust public regression in
  `crates/modsec/tests/request_fields.rs` (tests beginning at line 101);
  native fixture command and result immediately above.
- **Expected:** native v3.0.17 supports bare and ordinary keyed targets for
  multipart file sizes; preserve per-part field/size association, repeated
  occurrences, and distinguish zero-byte parts from absent multipart data.
- **Rust actual:** synthetic public API regressions cover keyed `fruit` size
  4, bare size 5, keyed zero-byte `empty`, absent collection, and malformed
  multipart error control. Workspace tests pass (see PR #331 evidence). These
  establish only the declared in-memory implementation behavior; this is not
  a paired Rust/native runtime comparison of all these cases.
- **Limitations:** native fixture is one ordinary synthetic multipart case
  (1 passed); no regex, host metadata pairing, disk paths, file I/O, or traffic.

## T-2659: populated public-API reproduction and bounded fix

- **Status:** implemented locally; independent verification pending (not closed).
- **Base:** `7d6a600250497289671bb560874c830789ce7d1f`.
- **Evidence:** `verification/files-host-metadata/` contains the native C++
  public-API runner, fixture generator, exact rules/bodies, raw before/after
  output, reproduction commands and scope note. The Rust counterpart is
  `crates/modsec/examples/files_metadata_probe.rs`.
- **Confirmed:** native multipart FILES is absent at phase 1, populated at body
  finalization, retained at response headers, and isolated across transactions.
  Duplicate fields retain both filename occurrences; keyed readback chooses
  the newest occurrence (ASCII-insensitive names), while bare readback in the
  observed GNU environment chooses the first for the supplied fixtures.
  Host labels previously leaked at phase 1 and were concatenated with parsed
  labels at phase 2, changing counts, matches and macro readback.
- **Fix scope:** raw multipart requests ignore explicit host labels, including
  absent/disabled/failed processing; only parsed metadata becomes rule-visible.
  With `SecRequestBodyAccess Off`, native still finalizes metadata while skipping
  phase-2 rules; Rust now retains that borrowed metadata for phase 3 as well.
  Parsed metadata is authoritative rather than additive; keyed duplicate
  resolution uses newest-first, while bare resolution uses the existing GNU
  collection-order model. Empty field-name parts are ignored, as native does.
  Caller data remains borrowed; no new unsafe or production dependency.
- **Preserved integration contract:** non-multipart host-only labels remain an
  explicit integration facility, immediately available as before. Native has
  no equivalent metadata injection API; this is not a native parity claim.
- **Related limits:** incomplete-body typed-error/continuation differences are
  independently tracked in `MULTIPART-TYPED-ERROR-001` (PR #1275). Extended
  `filename*` precedence is a separate parser capability; the public probe
  preserves the observed difference, not a claim this fix implements it.
  No CRS execution, filesystem-backed upload behavior, detectors, external
  traffic, or full multipart grammar coverage is claimed.

### PR #1280 garden lifecycle review follow-up

At 56b8e1392d567f5e1d0ae06bdb68da877be34313, reproducing public review
#7827174449's ordinary garden rules/body with explicit LF versus CRLF exposed
a parser framing limitation: LF fails in Rust but publishes filename/name in
unmodified native; CRLF matches. The original archive was unavailable, so its
exact bytes and reported all-Continue/empty-phase-2 trace remain unconfirmed.
Evidence: verification/files-host-metadata/garden* and README follow-up.
The parser now accepts both framing styles while preserving borrowed slices.
Permanent regression covers normal/zero-content files, phase timing, outcomes,
error status and isolation; existing malformed-input regressions remain.
Disabled-path error continuation is explicitly asserted and supported by
native integer return evidence. Independent review/verification and §6.4
per-object evidence remain pending; this record is not closed.
