//! Shared integration-test binary for ordinary, isolated audit projection cases.

#[path = "audit_harness/concurrent.rs"]
mod concurrent;
#[path = "audit_harness/destination.rs"]
mod destination;
#[path = "audit_harness/finalized_record.rs"]
mod finalized_record;
#[path = "audit_harness/json_sections.rs"]
mod json_sections;
#[path = "audit_harness/log_parts.rs"]
mod log_parts;
#[path = "audit_harness/missing_facts.rs"]
mod missing_facts;
#[path = "audit_harness/section_h.rs"]
mod section_h;
#[path = "audit_harness/serial_parts.rs"]
mod serial_parts;
#[path = "audit_harness/text.rs"]
mod text;

#[path = "audit_harness/intervened.rs"]
mod intervened;
#[path = "audit_harness/serial_file.rs"]
mod serial_file;
