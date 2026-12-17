# AUDIT-JSON-UNSELECTED-RESPONSE-MIME-001

- **Category/status:** Confirmed semantic difference; fixed in this change, pending independent review and native re-verification.
- **Scope:** JSON audit response body (`SecAuditLogFormat JSON`, part E) when the response `Content-Type` does not match configured `SecResponseBodyMimeType`.
- **Discovery source SHA:** `cf12c15271074db8283c3c12b6b9bc0f8db34a86` (T-2454 independent v3.0.17 comparison; artifact `e9f42ead-e825-47ef-bf67-a83ad7ea60d4`). Rust reproduction checkout: `8854e70f6fe993b22d3d6f8888bc22ea8b1af801`.
- **Reference:** unmodified ModSecurity v3.0.17 as configured by the comparison report. Rules/configuration and synthetic inputs came from the supplied artifact; no external traffic was used.

## Minimal case

Configure `SecResponseBodyAccess On`, `SecResponseBodyMimeType text/plain`, JSON audit parts `ACEZ`, and send ordinary synthetic response bytes `persimmon\nloquat` with `Content-Type: application/fruit`. A benign request-body rule with ID `885301` makes the transaction auditable. Both sides returned HTTP status `203`; request witness `885301` matched. `submit_response_body` reported `retained_len 0`, and neither side emitted a response-body message. Native JSON serialized response body as empty; Rust serialized the supplied response bytes.

## Fix and regression

JSON rendering now uses the engine's existing response MIME selection predicate before emitting host response bytes. A nonmatching media type serializes an empty `response.body`; selected ordinary media and configured partial-body truncation retain their previous output. Regression: `crates/modsec/tests/audit_harness/text.rs::json_audit_omits_response_bytes_when_response_mime_is_unselected`.

## Evidence and limits

- Source versions: Rust reproduction at `8854e70f6fe993b22d3d6f8888bc22ea8b1af801`; comparison source recorded by T-2454 at `cf12c15271074db8283c3c12b6b9bc0f8db34a86`; reference is unmodified v3.0.17.
- Fix/check source SHA: `d99227fec22b9034941107e088c23d69bf3c1b59` (fix commit `50f457c43aa671c2ee75565c013bcc5dd09bd00c`, followed by formatting-only commit `d99227fec22b9034941107e088c23d69bf3c1b59`).
- Synthetic body bytes: request `nectarine`; response `persimmon\nloquat`; response content type `application/fruit`; selected type `text/plain`; status 203; witness rule ID 885301.
- Commands: `cargo test --locked -p modsec --test audit_harness json_audit_omits_response_bytes_when_response_mime_is_unselected`; `cargo test --locked -p modsec --test audit_harness json_audit_serializes_selected_ordinary_bodies_only`; `cargo test --locked -p modsec --test audit_harness json_audit_uses_processed_partial_body_prefixes` (all passed after fix; first was observed failing before fix).
- The initial native comparison is the independent T-2454 evidence, not a fresh comparison in this implementation turn. This record does not claim full JSON parity, all MIME/header edge cases, or independent post-fix native verification. The supplied comparison reports only the stated ordinary case and associated positive cases.
