# Synchronous response-body submission

`Transaction::submit_response_body` is an additive, whole-body API for hosts that need the response-limit decision while supplying a body, after response headers and before phase four. It returns a `ResponseBodySubmission`; `intervention_status: Some(code)` means the engine requests that status from the host. It does not mean that the response already has that status, nor that phase four ran. The host can then observe any intervention immediately and decide whether to continue driving the transaction.

The method synchronously applies response access, MIME selection and the configured response limit. An eligible oversized body under `Reject` requests 403 and retains an empty engine view; `ProcessPartial` retains only the allowed prefix without an intervention. An ineligible MIME body is not retained and does not request an intervention at submission. Exact applicability follows the configured MIME list. These decisions do not imply streaming: this API accepts one complete borrowed slice.

Measured `SecResponseBodyMimeTypesClear` followed by an explicit MIME entry is a distinct configuration: the paired native control retained under-limit bodies for both media, rejected oversized bodies for both, skipped phase-four rules, and still ran phase five. The new API preserves that narrow observed combination. The control was not used as a selected-versus-unselected comparison, and no broader clear-list claim is made.

`Transaction::response_body()` continues to return the original host-supplied bytes. `retained_response_body()` reports the engine-retained view after submission (and after a later phase-four evaluation). The source slice is never modified. Submission does not evaluate rules; explicitly call `process_response_body()` to run phase four. For a selected rejected body, phase four still runs against the empty retained view, so unconditional phase-four rules may execute even though submission already returned an intervention request. Phase-four's return value and the host's actual response status are separate observations.

The older `attach_response_body` remains a pure borrowed attachment and keeps its existing phase-four limit behavior. Do not use both methods for one transaction. Both are single-use, and submission must follow successful response-header processing. `ResponseAttachmentError` reports invalid ordering or duplicate body input.

Known follow-up: with the paired configuration's P5 `logdata:%{RESPONSE_BODY}` action, Rust currently returns `State(InvalidMacro("RESPONSE_BODY"))` when the submitted media is ineligible and phase four therefore has no body view. This is an existing unavailable-body macro behavior also present with the old API; it is not converted into a silent phase result here. The native comparison and exact rows are recorded in the §5.5 evidence.

```rust
use modsec::{Engine, Header, Outcome, Request};

let rules = Engine.load(concat!(
    "SecRuleEngine On\n",
    "SecResponseBodyAccess On\n",
    "SecResponseBodyMimeType text/plain\n",
    "SecResponseBodyLimit 5\n",
    "SecResponseBodyLimitAction Reject\n",
))?;
let headers = [Header { name: b"Content-Type", value: b"text/plain" }];
let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
assert_eq!(tx.process_response_headers()?, Outcome::Continue);
let body = *b"banana";
let result = tx.submit_response_body(&body)?;
assert_eq!(result.intervention_status, Some(403));
assert_eq!(tx.response_body(), Some(&body[..]));
assert_eq!(tx.retained_response_body(), Some(&b""[..]));
assert_eq!(tx.process_response_body()?, Outcome::Continue);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Measured boundary

The isolated paired evidence under `verification/probes/paired-media/T-1342-native/` compares native v3.0.17 append with Rust's old attachment/phase calls and this additive submission API. The experiment used same physical rules and byte fixtures, selected `text/plain`, explicit unselected `application/octet-stream`, fresh transactions, and 4/5/6-byte bodies at a five-byte cap. It records native return codes, retained view, immediate intervention polls, phase markers, and delayed polling controls. The evidence is participating designer data and author self-test, not independent verification. See the paired report for hashes, commands, raw outputs, and limits. It does not establish streaming, other media types, or all configurations.
