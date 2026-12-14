# MULTIPART-KEYED-SELECTOR-001

- **Category/status:** semantic difference; regression added, pending independent confirmation.
- **Scope:** `MULTIPART_PART_HEADERS:<field-name>` and `&MULTIPART_PART_HEADERS:<field-name>` for parsed text multipart parts. No upload/file behavior.
- **Found at:** `d01767dcca2a73caf2826f0edf796dee13f65405` (PR #206); native differential evidence is comment 7715577860 on PR #204, tested against unmodified ModSecurity v3.0.17.
- **Observed:** on a synthetic `fruit` field with `X-Label: persimmon`, `X-Note: ripe`, and repeated `X-Label: quince`, native keyed selector `MULTIPART_PART_HEADERS:fruit` matches the first label and note but not the second duplicate. The host raw header accessor still retains both raw lines in order. These are distinct interfaces and must not be made identical.
- **Evidence limits:** native observation establishes matchability only for that fixture; it does not establish full enumeration, arbitrary duplicate-field aggregation, all count behavior, or other multipart cases. CRS loading is diagnostic only.
- **Regression:** `crates/modsec/tests/request_fields.rs::multipart_part_header_selector_uses_field_key_not_raw_header_name` covers keyed direct matching, repeated header distinction, multiple fields, and field-key vs raw-header-name. Existing count regression covers present/absent field keys. Verify exact native behavior and extend this entry as evidence becomes available.
- **Root cause/fix:** prior Rust lowering treated the selector key as an HTTP part-header name. Resolve it against the multipart argument/field key and expose first occurrence per header name for keyed lookup, without changing the raw accessor.
- **Status:** implementation and self-test pending review; do not close until independent exact-version verification and permanent regression confirmation.
