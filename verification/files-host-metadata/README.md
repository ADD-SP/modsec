# FILES host metadata evidence (T-2659)

Base: `7d6a600250497289671bb560874c830789ce7d1f`. Unmodified installed
ModSecurity v3.0.17, `/usr/local/lib/libmodsecurity.so.3`; source archive hash,
compiler/library/toolchain versions and inherited Cargo environment are in
`environment.txt`. No native instrumentation or production native dependency.

## Reproduce

From the repository root:

```sh
verification/files-host-metadata/run.sh
python3 verification/files-host-metadata/compare.py
```

`run.sh` records the exact compiler and public API runner commands. It creates
only ordinary local inert multipart fixtures: fruit/plum text, client filename
labels, empty and repeated fields. It uses no network, detector/security rules,
or stored-upload extraction. Local input/output files are ordinary probe
fixtures, not application upload storage. Both engines load the identical
`probe.rules` once and create POST followed by fresh GET transactions with that
ruleset. Rust additionally receives the conflicting borrowed host label
`fruit=host.txt`; the native API has no metadata-injection equivalent. Permanent
regressions also run with no host labels and with two conflicting host labels.
The Rust body is already borrowed before phase 1; native receives body bytes
after headers. This intentionally tests publication, not buffer implementation.

The baseline executable was built with the new public-API example against the
unchanged base production source:

```sh
cargo run --locked -q -p modsec --example files_metadata_probe -- \
  verification/files-host-metadata/probe.rules \
  verification/files-host-metadata/ordinary.body \
  'multipart/form-data; boundary=fruit' host
# Before rebuilding that executable against the fix:
for body in verification/files-host-metadata/*.body; do
  echo "CASE $(basename "$body")"
  target/debug/examples/files_metadata_probe \
    verification/files-host-metadata/probe.rules "$body" \
    'multipart/form-data; boundary=fruit' host
done > verification/files-host-metadata/rust-before.stdout
```

To replay the baseline, use an isolated base checkout and copy only the example
and verification fixtures from this PR into it before building. The production
source must remain at the stated base. `rust-before.stdout` is the actual
pre-fix run, not reconstructed expected output.

## Observations and fix

- Native phase 1 has zero FILES/FILES_NAMES; finalization populates phase 2,
  retains phase 3, and does not leak into the fresh transaction. Previously
  Rust exposed host labels early and merged them with parsed labels later.
- Duplicate field names, including ASCII case variants, preserve both files.
  Native keyed macro readback chooses the newest filename; bare readback for
  these fixtures chooses the first. Identical filenames under different names
  remain two entries. The fix uses parsed data as authoritative, newest-first
  keyed selection, and the existing GNU bare collection-order model.
- Zero-byte files remain files. Empty filenames, empty field names, text-only
  fields, and empty multipart bodies have no FILES labels in these fixtures.
- With request-body rule inspection disabled, native still finalizes FILES
  and makes it available at phase 3, without executing phase-2 rules. The fix
  preserves borrowed metadata on that path. Disabled-path failures remain
  observable through body/processor error status without a fatal API return.
- Non-multipart host-only labels retain their explicit existing integration
  semantics, including immediate availability and occurrence order. This is
  not native metadata-injection equivalence; the public accessor retains the
  original borrowed labels even for multipart input.

`native.stdout` / `rust-after.stdout` contain raw returns and message traces;
`comparison.stdout` compares the semantic ordered message traces. It makes no
claim that native integer returns and Rust enums are ABI-equivalent. For normal
cases both return successful continuation; all probe rules are pass/log. Native
callback logging occurs during stage calls; Rust reads messages after calls.
Only trace comparison is projected; raw returns are not deleted or normalized.

## Explicit remaining differences (not passed cases)

1. `filename-star.body`: native prefers the extended `filename*` parameter
   (`star.txt`); Rust still uses the ordinary filename (`first.txt`). Tracked
   separately in `FILES-FILENAME-STAR-001`.
2. `incomplete.body` and `*-missing-boundary.stdout`: native returns success,
   executes phase-2 rules with empty metadata and retains empty phase-3 data;
   Rust returns `RequestBodyProcessing` and skips phase-2 rules. Both keep
   FILES empty after failure. Tracked in `MULTIPART-TYPED-ERROR-001` / PR #1275;
   this PR does not change enabled-path typed errors.
3. `*-off-status.stdout`: first POST transaction has the same status and
   metadata on both sides (ordinary success and incomplete error). Fresh GET
   native processor-error macro is `0`, Rust is empty. Added to
   `REQBODY-PROCESSOR-ERROR-001`; not normalized into a match.

These limits and no independent verification mean the gap is not closed.
No CRS execution, full multipart grammar, disk-backed uploads, or broad
compatibility conclusion is claimed.

## Checks

Production and permanent regressions at `46fa4ac80d04c91e594896e972b49c483ea54c70`:

```sh
cargo build -p modsec --locked
cargo test -p modsec --locked --test request_body_contracts multipart
cargo test -p modsec --locked --test phase1 \
  section_2_1_get_post_get_ruleset_is_transaction_local -- --exact
```

Run in a genuinely clean scratch container (`clean=true`, no preheat, no
`target/`, no `RUSTC_WRAPPER`), using a Git bundle of that exact checkpoint.
All passed (8 multipart tests; 1 §2.1 GET/POST/GET test). Full log artifact:
`517e56fa-587b-497c-884a-58e0209870ac` (SHA-256
`28732baf8229feeff1497e5cb2750718f35edd8cc5bc9d9efabe24fbd8c0f6d5`).
Additional affected tests, fmt and Clippy commands/results are recorded in the
PR; no workspace-wide or detector/security tests were run.

## §6.4 affected-object inventory and reachability

No unsafe function, unsafe block, unsafe impl, FFI contract, trait bound,
Cargo dependency or lockfile changes. Changed safe objects:
`modsec::variables::file_values`, `modsec::multipart::parse_with_headers`,
`modsec::multipart::disposition_name`, and
`modsec::Transaction::process_request_body_evaluate`; API documentation for
`modsec::Request::with_upload_metadata`. They retain borrowed filename/name
slices; ordering copies descriptors, not file bytes. Engine/Ruleset sharing and
Transaction non-static borrow/Send contracts are unchanged.

Indirectly reachable project-owned unsafe objects must not be omitted:

| Object | Reachability fact |
| --- | --- |
| `modsec::detector::detect_sqli(&[u8])` (internal unsafe block) | FILES rule candidates, transformations and rule order may reach `@detectSQLi` through the existing compiled operator dispatcher. |
| `modsec::detector::detect_xss(&[u8])` (internal unsafe block) | Same existing safe variable-resolution/evaluation path may reach `@detectXSS`. |
| `modsec::detector::{modsec_detect_sqli,modsec_detect_xss}` extern declarations and C bridge functions in `crates/modsec/detector_abi.c` | Invoked synchronously by the two safe wrappers above; signatures, retention assumptions, dependencies and input slice contracts are unchanged. |

No project unsafe impls were found by the source scan. PCRE2 and other dependency
internals may also receive rule values through unchanged safe dependency APIs;
this is reachability, not a new project FFI wrapper. All fixtures use ordinary
`@eq`/`@streq` and no detector calls. This inventory is implementation-side
information, **not safety clearance**; independent Safety Agent determines
applicable affected objects and evidence at the published head.

## Garden lifecycle review follow-up

Public review #7827174449 supplied the original garden rules but displayed body
line endings ambiguously. The original archive could not be retrieved:
download_artifact(6c2cffc5-6684-4979-bfc1-9d95a29a6f31) returned
"artifact unavailable". We therefore do not claim byte identity to that archive.
Using exactly those rules, field, filename, payload and Content-Type, the LF and
CRLF controls distinguish a real parser limitation: before this follow-up Rust
rejects LF-only framing with RequestBodyProcessing("multipart: MalformedPart"),
while native publishes leaf.txt/garden; CRLF matches on both engines. This
explains a line-ending-sensitive ordinary discrepancy, but does not reproduce
the reported all-Continue result with empty phase-2 logdata.

The general parser fix accepts LF and CRLF framing without normalizing/copying
the body; names, filenames and text values remain borrowed, CRLF framing bytes
are not included in values. It applies to initial/continuing boundary lines,
header termination and final boundaries. Existing malformed/truncated-body
error behavior is unchanged. No special field, fixture or rule-ID handling.

Reproduce from the repository root:

    bash verification/files-host-metadata/garden.sh
    cargo test -p modsec --locked --test request_body_contracts multipart

The script records both exact public-API commands; garden-before.stdout is
the actual pre-change run at 56b8e1392d567f5e1d0ae06bdb68da877be34313,
garden-after.stdout is the actual fixed run. Rules and both byte-distinct
fixtures are checked in. The native runner/library/config remain unchanged.
Permanent regression checks populated and empty file contents for both line
endings, phase-1 absence, phase-2/3 publication, public outcomes, error flag and
fresh-transaction isolation. The earlier disabled-error regression already
asserts Ok(Continue) for both successful and failed parsing, matching native
processRequestBody() == 1 in native-off-status.stdout; no change to that
return convention is justified by the review.

§6.4 inventory delta: only safe modsec::multipart::parse_with_headers and new
private safe slice helpers strip_line_ending / split_part_headers change;
borrowed values can flow to the previously inventoried downstream objects.
There is no new unsafe, FFI, dependency or lifetime contract. Independent
per-object evidence remains required; this is not safety clearance.
