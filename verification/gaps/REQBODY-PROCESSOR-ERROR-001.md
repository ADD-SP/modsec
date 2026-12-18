# REQBODY-PROCESSOR-ERROR-001 — Distinct request-body processor status

- **Category/status:** feature/compatibility gap; implementation present, independent Rust verification pending.
- **Origin:** ModSecurity v3.0.17 observation #678, PR discussion comment 7751299104, reported against Rust SHA `9626524f29136abd0c13051c16bfef80a0f8e8b0`: Rust rejected `REQBODY_PROCESSOR_ERROR`; native accepted it. The exact original fixture and raw observation were unavailable; no reconstruction is claimed.
- **Bounded follow-up scope:** harmless synthetic fruit labels only. No malformed bodies, security payloads, corpus, probes, or traffic.
- **Native evidence:** independent design-side observation archive `0631e51d-e849-4498-a55f-a0e871cd151d` (SHA-256 `7da701a83fc6270d992c6f8f3293c6e8c8d752877843702de3ef7515eda1e9a3`), containing the C++ public-API client, exact shared SecLang, fixtures, raw marker messages, unsuccessful adapter versions, environment/source/licensing notes, and reproduction script. It uses unchanged local ModSecurity v3.0.17; no instrumentation. See the artifact README and `reproduce.sh` for invocation.
- **Measured native behavior:** shared rules use `SecRequestBodyAccess On`, `SecArgumentsLimit 3`, JSON processor selection, and URI `/fruit?apple=query`. At both phase 2 and phase 3, marker values `(REQBODY_ERROR, REQBODY_PROCESSOR_ERROR)` were: JSON exact count `("0","0")`; JSON with one extra argument `("1","1")`; `text/plain` `("0","0")`; exact and extra URL-encoded forms `("","")`. Phase-1 snapshots for all five were `("","")`; both variables have one value even when empty. The paired JSON/form inputs contain only `apple`, `pear`, and optionally `plum` with ordinary values. Native load reported 37; public calls returned 1; no intervention, status 200. The archive contains the raw observations and exact bytes.
- **Important distinction:** native source examination found JSON processor success/failure writes both status fields, while URL-encoded extraction leaves them empty. Do not alias the variables or infer processor status from a general argument truncation. The examined no-files size-error branch was not executed and makes no assertion about its status. XML and malformed-body behavior are outside these measurements and must not be inferred here.
- **Rust implementation:** supported-name registration already existed. Transaction-local optional status now preserves unset/empty versus explicit false/true. JSON processing stores false on successful exact processing and true on argument-limit overflow or JSON parse failure; ordinary URL-encoded, XML, multipart and non-processor paths do not get fabricated values from this change. Variable resolution exposes empty/`0`/`1` distinctly; ordinary phase-two SecLang rules can read it. `REQBODY_ERROR` remains independent.
- **Rust regressions:** `crates/modsec/tests/json_argument_limit.rs`, `json_count_caps_combined_arguments_and_preserves_processor_error`, contrasts JSON exact and one-extra query+body argument counts through phase-two `REQBODY_PROCESSOR_ERROR` and `REQBODY_ERROR` markers; `non_json_body_processor_status_stays_empty` distinguishes blank from numeric zero for a URL-encoded body; `plain_unknown_format_status_is_zero_through_phase_three` checks explicit `0` markers and transaction getter through phases 2 and 3 for `text/plain`. These are Rust self-tests, not an independent paired execution against the native archive.
- **Original observation gap:** the originally reported #678 rule/input/raw output and the earlier original adapter versions were not present in the author checkout. The archive preserves the follow-up native adapter's failed versions, not the missing original #678 fixture. Do not claim it is the original case.
- **Closure:** pending independent Rust verification against the native archive and preservation of the native case/source artifacts in repository verification storage. Keep open until independently reproduced and permanently regression-tested.

## T-2659 adjacent non-processor control

- At `7d6a600250497289671bb560874c830789ce7d1f` (still observed at
  `46fa4ac80d04c91e594896e972b49c483ea54c70`), a fresh ordinary GET without
  Content-Type/body under `SecRequestBodyAccess Off` returns phase-3
  `REQBODY_PROCESSOR_ERROR` macro bytes empty in Rust, versus `0` in native.
  `REQBODY_ERROR=0` and empty FILES agree. This is not the JSON/form scope above.
- Public C++ runner/shared rules and complete traces:
  `verification/files-host-metadata/{native.cpp,off-status.rules,native-off-status.stdout,rust-off-status.stdout}`.
  Commands: `verification/files-host-metadata/run.sh` then
  `python3 verification/files-host-metadata/compare.py`. The comparison explicitly
  reports, rather than normalizing, this difference. No fix in T-2659; pending.

## T-2766 — General form state/value residual (fresh main reproduction)

- **Category/status:** semantic difference; form-state fix implemented, independent review/integration verification pending. Parent gap remains open.
- **Discovery SHA:** `58df8578be9d04e5203055ee8bf0db462bc88a54`.
- **Cases/evidence:** `verification/form-error-state/README.md`, exact shared rules and nine body fixtures, baseline load/value failures, fresh unchanged v3.0.17 public-client results and Rust results under `evidence/`. No earlier private artifacts were imported.
- **Expected/actual:** ordinary, exact, overflow and empty URL-encoded forms leave general and processor statuses present-empty through phases 2–5 in native; base Rust fabricated general `0`. Native processor diagnostic is present-empty; Rust omitted it and rejected count selectors for both diagnostic scalars. Native size overflow sets general `1` plus a size message while leaving processor error empty. JSON exact/plain zero controls and JSON overflow one controls were also executed.
- **Root cause/fix:** unconditional state setters collapsed unassigned form status to false; processor diagnostic resolver collapsed empty into absent. Preserve unassigned form success, retain explicit true errors, project a present-empty diagnostic, and use existing generic scalar counting. No status aliasing or fixture-specific production behavior.
- **Permanent regression:** `request_body_contracts::form_error_state`, all five phases, messages, scalar presence/count, argument cap, general macros and TX effects. `compare.py` preserves every held diagnostic difference instead of counting it as success.
- **Scope/exclusions:** JSON overflow diagnostics/TX diagnostic messages remain **held/different** (12 messages); processor-specific macro-copy resolution remains a separate task and **held/not executed**. Other processor/error classes and official full-suite/random validation are **held/not executed** by this bounded comparison. No claim to resolve the missing original #678 evidence.
- **Fix SHA/reverification:** source checkpoint and final check evidence identified in the task PR; independent reviewer and integration verification pending. Do not close this record on self-tests alone.

### T-2766 cumulative-main follow-up

Merger requested fresh cumulative verification with nearby merged JSON projection
and processor-copy changes. Main `41cff9b5cf085e21558c2c60fd06121aecac5431` merged
cleanly; source candidate `010b37a8eae338051068656efd45c25a3a2a625a` passed fresh
bounded native comparison (438 exact messages, 12 JSON diagnostic observations
HELD), workspace locked tests (2,407 passed; 15 ignored/HELD), clean locked build,
nightly fmt and affected all-target Clippy. Evidence and commands:
`verification/form-error-state/README.md` and `evidence/cumulative/` therein;
job `job-0000000000004799`. No additional production fix needed. Parent status
remains open/partial pending independent cumulative-head verification; JSON
diagnostic and processor-copy exclusions remain explicit, not counted passed.
