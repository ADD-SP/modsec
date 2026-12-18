# Audit storage residuals (T-2701)

Baseline: main `7dc9c0ff84512587f75bdb33c0c51e2429406956`.
Participating-author investigation, not independent confirmation.

## Directive admission

`load.cc` calls only the original public native RulesSet loader, with default
audit engine Off and synthetic path labels. No transaction, network or path I/O
is requested. `native-load.txt` records the 17 exact inputs and actual results.
Build/run:

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-storage-residuals/load.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2701-load
/tmp/t2701-load
```

pkg-config reports 3.0.17; runtime reports ModSecurity v3.0.17 (Linux).
Appendix A archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
No instrumentation or production reference linkage.
Reference scanner `CONFIG_VALUE_PATH` permits ASCII letters/digits and
`_/.*: \\()-`; quoted and unquoted spaces are accepted. Tabs inside a path,
single quotes, empty quoted paths, unmatched quotes, extra quoted operands and
other punctuation are rejected. Inline comments are accepted outside quotes.
The parser calls `setStorageDir` without checking existence. Repetition loads.

Rust now admits this directive through the generated declaration grammar and
canonical keyword normalization, validates the path alphabet/quotes, retains the
last value and exposes `RuleSet::audit_storage_dir`. Omission remains None;
a quoted single space is not collapsed into absence. The path is metadata only,
not filesystem authorization; existing destination and sink contracts are intact.
Native automatic persistence is **not** implemented. See
AUDIT-STORAGE-DIRECTIVE-001. This is accurate ordinary load admission, not a claim
of arbitrary physical continuation/comment-boundary or writer-initialization parity.

## Index schema: focused remaining capability

T-2691's shared evidence `a873c327-deb5-49cc-adb5-7d9f6a7aca84`
(SHA-256 `d773a6930532575440e237c8ad50033df462aaa5fe1161ec197cb0c5b333146e`)
retains both raw indexes and the unchanged original inputs at
`c55a45ed62fbd589c927dbda9f6dbe2d0707fcea`.
Its report `2fd9b4af-530d-4b3e-917d-d9580d9e42de` confirms 27 adapted
controls. A single On0 record suffices: native emits HTTP metadata, Rust emits
ID/path/length/MD5 TSV. These are observably different output schemas.

Passive original source inspection:
`src/transaction.cc:Transaction::toOldAuditLogFormatIndex` emits, in order:
Host (or dash), client address, remote user, bracketed local timestamp/offset,
quoted method + URI + HTTP/version, response status, response-body stream length,
Referer, quoted User-Agent, transaction ID, Referer again, filename, literal 0,
size rendered with `std::to_string(double)`, and `md5:hex` plus newline.
`src/audit_log/writer/parallel.cc` supplies the stored filename, actual record
length and digest. The existing Rust schema is documented in
`ConcurrentAuditSink` and deliberately remains unchanged.

Exact interface blocker: `AuditSink::write_record` receives only destination
and arbitrary caller-produced bytes; `ConcurrentAuditStore::sink` receives only
ID and compact timestamp. An AZ record has no method/URI, Host, Referer,
User-Agent, remote user, HTTP version, status or response-body length. Even parsing
a richer record cannot generally recover unselected fields. Compact timestamp
also lacks UTC offset. Fabricating these values would silently lose metadata;
changing the existing TSV default would break its published reader contract.

Focused follow-up AUDIT-HTTP-INDEX-001 requires a new opt-in metadata-bearing
sink/formatter, ordinary transaction snapshot plumbing (including retained byte
semantics), explicit local timestamp/offset, separate schema selection, and
known-input native comparisons with present/absent headers and nonempty response
bodies. Preserve current TSV API and synchronization/failure behavior. This is
a bounded design decision, not an assertion that compatibility is impossible.
No index compatibility or whole concurrent-gap closure is claimed.

### Fresh native index receipt

`native-storage.txt` is a fresh run of the already retained
`verification/concurrent-audit-storage/reference.cc` public-API consumer, compiled
with C++17, -Wall -Wextra -Werror and pkg-config flags in a private mktemp tree.
It uses independent synthetic apple/pear IDs and GET /garden, creates only its
private native output tree and removes it after all native objects are dropped.
Both zero-rule load and connection/URI/header/logging calls succeeded.
The On-equivalent AZ rows explicitly show method/URI/version/status metadata,
101.000000 byte lengths and per-record MD5 associations. This confirms the schema
inventory above without depending solely on historical receipts. No Rust-index
parity is claimed. The scanner and transaction source files compared byte-equal
to their entries in the Appendix A archive via tar -xOf | cmp.


### T-2710 follow-up

The historical blocker above is addressed by an explicit opt-in finalized HTTP
snapshot and index formatter. Default TSV and host-owned storage are preserved.
See `verification/audit-http-index/REPORT.md` and AUDIT-HTTP-INDEX-001 for fresh
public-API receipts, selectable regressions, tested range and pending independent
re-verification. This does not close automatic storage persistence gaps.
