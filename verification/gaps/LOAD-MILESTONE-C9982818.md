# Load-only milestone: c9982818db73d37b48178344b883733fc2da0f5a

Status: **observed load capability only; startup/applicability pending**. This is not the §2.2 phase-switch milestone and makes no claim that a full CRS profile is operational.

## Public evidence and scope

This report records the public merged evidence in PR #490 (report 7744873308) and PR #572 (report 7744849574), for the fixed Rust revision `c9982818db73d37b48178344b883733fc2da0f5a`. PR #490 is the Rust load-only receipt; #572 is the native comparison. Treat the reports as separate evidence, not as a single transaction parity run. The milestone includes those reports' declared included PRs; inclusion establishes provenance, not coverage beyond the observations below.

The Rust observation is 29 source-read receipt records (ordered file-read occurrences) for its reported profile. The native observation is a return count of 854 from the native loader. These are unlike quantities: 29 is not a rule count, unique-file count, or proof of semantic application; 854 is not a count of Rust records or a count of behaviorally equivalent rules. Neither establishes complete configuration, successful applicability/startup, or transaction behavior.

Reproduce the public load observations using the exact commands and profile recorded in the corresponding public reports: [PR #490](https://github.com/ADD-SP/modsec/pull/490), [PR #572](https://github.com/ADD-SP/modsec/pull/572). Do not substitute a different CRS checkout/configuration or interpret these as transaction commands. The original report commands are the reproducibility authority; this note intentionally does not reconstruct scenario inputs.

## Limits and outstanding gaps

The evidence concerns only its stated load profile and source identity. It does not demonstrate that the effective CRS setup/profile is complete, that all expected files/configuration are included, or that source revision/configuration agree between Rust and native runs beyond what each public report explicitly records. It does not establish semantic coverage of loaded declarations, runtime applicability, or CRS request/response behavior. Startup/applicability remains pending. Earlier reports remain historical evidence and are not superseded as transaction evidence.

No §2.2 switch is claimed: this evidence does not establish complete CRS loading with effective configuration, full official test execution, or a complete traceable difference/gap inventory on one fixed mainline SHA.
