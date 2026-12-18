# Malformed multipart observer diagnosis (T-2712)

## Reproduction and root cause

Clean starting main: `789a3bab1fcbd8ccd76cfa7d60cbcd0eb8f50596`.
`cargo test --locked -p modsec --test extension_regressions observer_tx_assignment -- --nocapture`
runs 13 tests: 11 pass and two fail at the legacy `RequestBodyProcessing`
assertions. This is not caused by #1306 or #1303.

The exact transition is `52db6128e53bae5a330e0e2dcb632883b262b65b`
(`Complete malformed multipart body processing`, later included in #1275).
The same targeted command passes all 13 tests at its parent and fails exactly
the two assertions at that commit. That change intentionally fixes native
compatibility but missed these observer fixtures. Subsequent multipart parser
result changes retain that completion policy. Restoring the old early abort
would regress the permanent `request_fields` native-completion assertions.

## Native public-API check

`native.cpp` loads the exact rules from each failing fixture and sends the same
13-byte body `not multipart` with `multipart/form-data; boundary=b`. A third
control makes the strict-error rule disruptive. There is no instrumentation.

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 -Wall -Wextra verification/malformed-multipart-observers/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/multipart-observers
/tmp/multipart-observers
```

Installed runtime reports `ModSecurity v3.0.17 (Linux)`; pkg-config reports
`3.0.17`, flags `-I/usr/local/include -lmodsecurity`. Official source archive
SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

| Scenario | Load | Header/body rc | Intervention | Strict | TX.picked | Retained message IDs |
| --- | --- | --- | --- | --- | --- | --- |
| Prefix messages | 3 | 1 / 1 | none | 0 | absent | 630, 632, 631 |
| Query chain | 2 | 1 / 1 | none | 0 | plum | none (`nolog`) |
| Disruptive control | 1 | 1 / 1 | 403 | 0 | absent | 910001 |

Native also delivers ordinary server log messages for 630, 632 and 631. Thus
`failed` is merely the fixture's message text: that rule actually succeeds.
The prior expectation of only two messages is also stale, not just the error
assertion. Rust's strongly typed host errors do not imply every native parser
condition must abort a phase. Current production constructs no
`RequestBodyProcessing` error; that public variant remains available for source
compatibility.

## Resolution and limits

Preserve two independent contracts: malformed multipart completes phase 2 and
retains/observes its messages and earlier TX writes; a genuine typed extension
failure aborts phase 2 without losing earlier messages or writes. Use the public
fallible operator API for the latter, including downcasting its source. Do not
restore the incompatible production abort or special-case fixture inputs.

Scope is these fixtures and observer bookkeeping, not full multipart parsing,
all malformed bodies, upload lifecycle, or independent closure of
`MULTIPART-TYPED-ERROR-001`. Native cannot implement Rust custom extensions;
their typed-error checks are API regressions, not native parity claims.

## Historical targeted runs

All runs use the command above, unchanged source at each detached checkout,
and inherited Cargo settings (including shared caches). They are not clean-build
claims.

| Revision | Result |
| --- | --- |
| `52db6128e^` | 13 passed |
| `52db6128e53bae5a330e0e2dcb632883b262b65b` | 11 passed, same 2 failures |
| `3e669376d` | 11 passed, same 2 failures |
| `5a2ab31ee` | 11 passed, same 2 failures |
| `4b2983b6a` | 11 passed, same 2 failures |
| `789a3bab1fcbd8ccd76cfa7d60cbcd0eb8f50596` | 11 passed, same 2 failures |

## Section 6.4 impact inventory

No executable production code, unsafe block, unsafe function, unsafe impl,
FFI boundary, safety contract, generic bound or dependency changes. The only
production edit clarifies the existing error variant's Rustdoc. Added test
operators use the existing safe extension API and contain no unsafe code.
Consequently there are no newly or indirectly affected section 6.4 objects;
this is an inventory for independent review, not a replacement for safety
evidence if a reviewer identifies an affected object.
