# Request body length in retained messages

For the measured phase-2 ordinary `text/plain` request cases, textual expansion of `%{REQUEST_BODY_LENGTH}` in `msg` and `logdata` emits the decimal length for nonempty bodies, but emits no text for an empty body. Consequently, a rule such as `msg:'length=%{REQUEST_BODY_LENGTH}'` retains `length=` for an empty body.

This is distinct from the numeric variable view: `REQUEST_BODY_LENGTH @eq 0` still matches an empty body. The scope is limited to phase 2 and measured lengths 0, 4, and 5; it does not establish behavior for omitted bodies, other phases, APIs, policies, or body media types. See [the paired gap record](../verification/gaps/REQUEST-BODY-LENGTH-MSG-LOGDATA-001.md) for exact rules, outputs, reproduction and limitations.
