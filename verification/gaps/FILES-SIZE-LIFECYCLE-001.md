# FILES size publication and singular projection

- Category: semantic difference; implementation pending independent confirmation.
- Found on: `fe6c832352647d388fe378bfca5f8def82a48df1` (T-2695 checkout verified at the same SHA).
- Task: T-2692.
- Evidence: `verification/files-size-lifecycle/`: synthetic fixtures, generator,
  exact rules, native public-API observations and Rust before observations.
- Reference: unmodified Appendix A v3.0.17, archive digest and installed runtime
  identity in `provenance.txt`; uses `files-host-metadata/native.cpp` without
  instrumentation. No traffic or actual uploaded files; inert in-memory text.
- Native: combined size is one empty scalar before any named file is finalized,
  including phase 1 and absent/text-only forms. An empty file instead publishes
  `0`. With request-body access Off, phase 2 rules are skipped but finalized sizes
  remain visible in phase 3. A keyed size macro selects the newest repeated
  case-insensitive field name; targets retain all sizes. Bare macros use the
  existing selected GNU dictionary-order policy. Empty filename parts do not
  publish file sizes. Filename/name observations are retained alongside sizes.
- Rust before: unconditional sum produced `0` when native produces empty;
  Off discarded sizes, keyed macro chose oldest, empty filename added a size.
- Fix: preserve empty-versus-zero distinction from the parsed snapshot, retain
  sizes alongside metadata on disabled inspection, select singular macros
  independently of all-value targets, publish sizes only for nonempty filenames.
- Permanent regression: `request_body_contracts::multipart_file_sizes`;
  reproduction commands and limits in the evidence README.
- Related separate admission issue: `FILES-SIZE-COUNT-001.md`.
- Scope: ordinary CRLF multipart names/filenames, repeated names including case
  variants, distinct names, empty file/name/filename, absent and text-only forms,
  request/response phase progression and fresh transaction isolation. No full
  multipart grammar, extraction, extended filename syntax or filesystem claim.
- Independent confirmation remains pending; this record is not closed.

## Current-main integration follow-up

Integrating main `235bfe7b8b110b4a720fd8807dfcdb67f0d372ce` exposed a
return-type mismatch in the disabled-body metadata branch: #1275 changed
`parse_with_headers` from `Result` to completed data plus an optional stopping
reason. The disabled branch now consumes that structure and retains completed
sizes/metadata on `TooManyFields`, matching the enabled branch's local-bound
policy. Syntax errors retain the disabled branch's existing error-publication
policy; no broader malformed-body parity is claimed. The existing enabled-body
malformed control now asserts #1275's successful completion rather than the
superseded typed failure. Permanent shared-harness regression covers 1, 10,000,
and 10,001 inert in-memory parts, later size/name/filename reads, repeated body
processing, and a malformed disabled-body control. This is integration and
retention evidence, not new native equivalence or independent confirmation.

The broader affected run `job-0000000000004747` at `0068e623` passed lib
(321), multipart request fields (13), section 2.1 (1), fmt and all-target Clippy,
but failed the preexisting host-metadata malformed control (53 passed / 1
failed in request-body contracts). Its typed-error expectation predates #1275.
The control now explicitly asserts enabled malformed completion, empty FILES
through phase 3, absent processor status and no host-label publication, following
the current enabled caller policy. This update does not claim native status
parity and does not change production behavior. A targeted rerun passed (1).

## Repaired-main integration

The final tree integrates repaired main `3e669376db4b040c38b95ff487cce227ea5f2b3b`
(#1304). Its multipart adaptation is not duplicated: the disabled branch keeps
main's completed metadata and error-publication policy and additionally retains
completed sizes. This supersedes the earlier integration branch's special
`TooManyFields` error suppression. The bound regression still verifies retained
sizes, names and filenames; no native error-status parity is claimed for that
local resource bound. The host-metadata malformed expectation update above is
retained. Independent native confirmation remains pending.
