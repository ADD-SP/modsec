# FILES_COMBINED_SIZE count target admission

- Category: missing functionality; implemented, independent confirmation pending.
- Found on: `fe6c832352647d388fe378bfca5f8def82a48df1`; task T-2692.
- Evidence: `verification/files-size-lifecycle/{On.rules,native.txt,before-count.txt}`.
- Native accepts `&FILES_COMBINED_SIZE "@eq 1"` and matches one scalar at
  phases 1, 2 and 3 even when its value is empty. Rust rejected the same full
  rules as unsupported count target. This is a separate loader admission cause
  from the publication/value differences in FILES-SIZE-LIFECYCLE-001.
- Fix: admit the scalar to the existing request count resolver, without changing
  generic count semantics or admitting unrelated variable families.
- Permanent public regressions share `request_body_contracts::multipart_file_sizes`.
- Independent confirmation pending; not closed.
