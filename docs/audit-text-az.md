# Bounded A/B/F/Z audit text projection

`Transaction::serialize_audit_text` is an explicit, synchronous, in-memory API. It does not perform I/O, route records, or change audit policy. After eligible logging finalization it emits selected A/B/F/Z sections in canonical order. A uses the caller's validated timestamp, boundary, and transaction association label, plus supplied transaction unique ID (when present) and actual client/server address and port. Address/port facts must all be present; missing facts return `IncompleteConnectionFacts`. B contains the actual request method, URI, protocol, and attached ordered request headers. F contains the actual response protocol/status and attached ordered response headers. Missing section facts are typed `MissingSectionFacts(B|F)` errors; attached empty headers are distinct from missing headers. Other selected sections return `UnsupportedSection`. Text delimiters and whitespace/control bytes are rejected rather than escaped. B/F are bounded ordinary start-line/header projections, not every Native section or a complete ModSecurity serial audit record. Endpoint syntax is host-supplied and not validated as an IP/port. Only synthetic benign values should be used in examples and local tests.
# Native F protocol compatibility

`serialize_audit_text` preserves the legacy response-protocol projection. Call
`serialize_audit_text_native` when matching Native v3 response start-line
selection is required: F uses the supplied request protocol while retaining
the supplied status and ordered response headers. The native-compatible path
returns `MissingSectionFacts(F)` if the request protocol is unavailable; it
does not guess from response metadata. Both methods are in-memory and leave
host response facts untouched.

Protocol values are borrowed bytes. In the Native-compatible path, a supplied
request token (for example, HTTP/1.0) is rendered byte-for-byte before the
known response status; the response protocol does not override it. A supplied
empty response protocol remains an explicit empty value for the legacy method,
while a missing required request protocol remains a typed missing-facts error.
An attached empty response-header list remains distinct from absent headers.
This is a bounded Native F start-line behavior, not a change to host response
fields, B selection, or the full Serial API.

# Native Serial ordinary response line rendering

In the opt-in `serialize_audit_serial` path, LF and CR bytes in a nonempty selected
ordinary response body (E) are rendered as printable `\\x0a` and `\\x0d`; request body C
remains byte-for-byte. This is a narrowly observed line-ending behavior, not a
general binary-body escaping guarantee. The API remains in-memory and does not
alter host body facts or sink behavior.
