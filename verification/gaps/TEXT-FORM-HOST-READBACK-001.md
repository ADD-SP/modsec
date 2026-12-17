# TEXT-FORM-HOST-READBACK-001: existing ordinary text-field name host view

- Category: documentation / excluded missing-capability hypothesis.
- Status: host readback already supported in measured scope; documentation corrected;
  independent review pending. No new accessor or production behavior change.
- Examined main: `029c38c1a8ea14c5784d2d21f04437e06ff6f96d`.
- Scope: correctly encoded in-memory text fields, explicit request-body access On.
- Observation: existing `Transaction::request_body_arguments()` returns ordered
  byte-oriented names and values, including duplicates and empty values, after
  processing and in later phases. Pre-body and fresh no-body transactions do not
  expose prior names. Rustdoc's URL-encoded-only wording was misleading.
- Evidence: `TEXT-FORM-HOST-READBACK-001/README.md`, raw paired outputs, full and
  reduced fresh fixtures and reproduction script. Exact field-name rule matches,
  counts and retained name projections agree on 48 ordered native/Rust messages.
  Host slice ordering is a Rust convenience, not a claim about native host API.
- Public confirmation: #1224 comment #7820384899 confirms the original On-access
  projection scope independently; its unsupported host-selector limitation is
  clarified by this existing typed slice. No old artifacts were consumed.
- Adjacent disabled-access observation from that public comment remains unresolved
  metadata only; not tested, investigated or changed by this task.
- Separate ordinary all-match rule observation: `NAME-ALL-MATCH-PROJECTION-001.md`.
- Permanent regression: `request_body_contracts::multipart_names::enabled_text_names_are_already_available_through_host_argument_bytes`.
- Limits: no general multipart claim, native slice-order claim, official suite,
  security testing, or production change. Fresh comparison is author evidence.
