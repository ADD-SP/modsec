# SECACTION-HOST-OBSERVATION-001

- Category: verification fault (originally pending investigation).
- Status: open; author correction recorded, independent confirmation pending.
- First observed: public #1364 comment 7837487535, main `7b4837896f2db6d31e2a9a3a9c2a4dbbdbbafbd1`, case 289302.
- Reported: native stage return 1/no retained messages versus Rust Deny 403.
- Correction: stage success does not imply absence of a host intervention. The original native raw output lacks intervention fields. Fresh pristine v3.0.17 execution of unchanged original source reports request-header stage return 1 **and** intervention true/status403/disruptive1, twice, matching Rust host outcomes.
- Scope: original combined source and reduced inert redirect/drop/pass controls, full paired stage schedule. Does not invalidate original target-exclusion observations or establish full logging parity.
- Evidence: `verification/secaction-order/README.md`, `evidence/original*`, `corrected-*`, `paired-results.json`; original rule artifact d01b2e9d-b12c-44dd-8d9c-c0503de101fd, original raw artifacts 518e1e95-c401-49e1-b948-c7b6e76e17e8 and 1ef67796-6904-4987-8962-4f02ede367a7. Original harness artifacts unavailable, explicitly recorded in README.
- Task: T-2894. Separate real missing semantics: SECACTION-DEFAULT-BEFORE-DISRUPTION-001. No self-closure.
