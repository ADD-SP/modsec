# ENV-CROSS-TRANSACTION-SETENV-001: setenv visibility across transactions

- **Category:** semantic difference
- **Status:** open
- **Discovered on:** main `26ccc7b61f7311f07f0a7e2ad4d7100cb790258a` (T-3199 independent verification)
- **Scope:** synthetic `setenv` write followed by a later transaction in the same process and RulesSet, reading `ENV`; broader process environment behavior is untested.
- **Expected (v3.0.17):** process-wide environment value established by the first transaction remains visible through `ENV` to the later transaction; the later GET matched rule 319902 and denied.
- **Actual (Rust):** the later GET continued; ENV did not persist across transactions.
- **Evidence/case:** T-3199 evidence artifact `0f415fc8-0fc1-4caf-a86b-f0a40912d8ed`; related deliberate deferral documented in PR #1502. T-3199 reported no matching prior gap record. Fresh-process GET-only and nonmatching GET→GET controls did not match. T-3202 has a pending fresh Engine/RulesSet same-process control; this record does not claim that control's result.
- **Reproduction:** use the paired native/Rust synthetic public-API case recorded in the T-3199 artifact: execute POST matching `setenv`/deny rule 319902 then GET in the same process and RulesSet, inspecting GET's phase result and matched rule. Compare fresh-process GET-only and nonmatching GET→GET controls. The artifact contains the original inputs, outputs and exact commands.
- **Root cause notes:** native `setenv` calls process `setenv`, and `ENV` imports `environ`; Rust currently models ENV as transaction-local, so process-wide changes are not carried into later transactions.
- **Phase-2 fix scope:** reconcile process/engine/ruleset visibility and host-observable ENV semantics with v3.0.17, preserving intended transaction isolation elsewhere; independently verify same-process and fresh-process controls and related variants. No fix is claimed by this documentation entry.
- **Related:** T-3199; PR #1502 (documented deliberate compatibility deferral).
