# T-1360 follow-up: retained request-body error logdata

This is an addendum to the original T-1318 measurements; it does not replace
the full native fixture, the reduced paired fixture, or their raw outputs.

Driver-corrected native evidence is public comment #7753572847 on #714 (the
earlier aligned logdata snapshot was 1318102 on native source snapshot
7888255c). It reports **two** native over-cap issues: the observed
`REQBODY_ERROR` value was `0` rather than `1`, and the native diagnostic reason
was the body-limit reason rather than the Rust parser reason. This means the
original file's broader claim of aligned error status is not valid and remains
unresolved. The current Rust example client prints expanded message text, not
`REQBODY_ERROR` logdata, so its old output is not evidence of Rust logdata.

The new permanent regression in
`crates/modsec/tests/request_fields.rs::json_no_files_limit_retains_measured_error_message_without_changing_parser_policy`
directly retains the `logdata:%{REQBODY_ERROR_MSG}` expansion and checks its
exact bytes, as well as the typed error accessor. At cap 16, valid 16-byte
`{"fruit":"pear"}` has no error, parses its field, and produces no diagnostic
message. Valid 17-byte `{"fruit":"peach"}` sets Rust's typed
`request_body_error()` true, exposes the measured body-limit string, does not
parse the over-cap JSON, and retains those same bytes in message logdata. A
fresh pear transaction remains error-free. No conclusion about Rust's
`REQBODY_ERROR` variable expansion is made by this particular test; the
previous fixture records those observations separately.

The body-policy inspection still distinguishes the ordinary total limit from
the optional non-file cap: the total limit decides host rejection, while a
non-file cap may set the inbound-data error without rejection. Processor
parsing is skipped on any inbound-data error, including a total-cap partial
prefix; it is not limited to the no-files-only branch. This follow-up does not
change that policy. The existing `BodyPolicy` tests cover `ProcessPartial`
returning a nonempty bounded inspected prefix; no claim is made here that a
processor parses that prefix after an inbound-data error. This is a disclosed
behavioral boundary, not a new total-cap compatibility finding.

Exact targeted regression command on the author working revision:

```sh
cargo test -p modsec --test request_fields json_no_files_limit_retains_measured_error_message_without_changing_parser_policy -- --exact
```

Result: 1 passed, 0 failed (request_fields target; 86 filtered out). Rust raw
bytes are asserted through `Transaction::message_logdata_bytes(0)`; the
assertion is not based on formatted debug output. No fixture cap, status code,
or request-input policy was changed. This is an author regression, not an
independent native remeasurement. See native evidence in comment #7753572847
for the bilateral observation and its limitation.
