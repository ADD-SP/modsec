# Reading body variables

`REQUEST_BODY` and `RESPONSE_BODY` are unkeyed SecLang byte scalars, usable alone
or in target unions. Keyed forms such as `REQUEST_BODY:name` are rejected.

`Transaction::readback` accepts the two bare names case-insensitively and returns
one unkeyed borrowed value. Before body processing the scalar is empty, even
when the host already attached future body bytes. After processing it contains
the inspected request or selected retained response bytes. Disabled/rejected
processing yields empty; partial processing yields only the retained prefix.
Skipping request-body processing does not publish its host attachment.

Use `request_body()` / `response_body()` to inspect original host attachments,
including the distinction between absent and explicitly empty. Generic body
readback instead represents the rule-facing scalar, not attachment presence.
It does not run a phase or copy the body.

Existing request Reject phase execution differences remain open; no complete
native compatibility claim follows. See
[reproduction, evidence and limitations](verification/body-projection/README.md)
and [the gap record](verification/gaps/BODY-SCALAR-PROJECTION-001.md).
