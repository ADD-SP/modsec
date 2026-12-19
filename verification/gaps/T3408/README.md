# T-3408: identity fixture compatibility

## T3408-ACTION-SETUID-001 (confirmed runtime semantic difference)
- Category: semantic difference; scope: action execution / dynamic setvar destination.
- First observed at: `d83f4b6384f984da440b2c2a904165ded4de1bf6`.
- Input: unchanged official v3.0.17 fixture `test/test-cases/regression/action-setuid.json#1`; exact rules and command are captured in `../T3408-action-setuid-rust.txt`.
- Expected (official fixture): request headers complete with HTTP 200 and `USER.score` updated.
- Actual Rust: load accepted, `process_request_headers` returns typed `State(InvalidName("USER.score"))`; subsequent phases return `PreviousExecutionFailed`.
- Evidence: `../T3408-action-setuid-rust.txt` (captured public API output). Root cause investigation / fix and independent native comparison remain open.

## T3408-IDENTITY-LOAD-001 (reproduced as already fixed on this revision)
- Category: regression check / scope: SESSIONID and USERID target admission.
- At `d83f4b6384f984da440b2c2a904165ded4de1bf6`, `cargo test -p modsec --test identity_load --locked` passes; both target labels are accepted.
- Public fixture probe independently accepts and executes the unchanged `variable-SESSIONID.json#1/#2` and `variable-USERID.json#1/#2` rules arrays. Captured outputs are in the PR evidence / raw probe artifact.
