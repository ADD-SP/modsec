# AUDIT-RELEVANT-STATUS-001 ordinary-scope follow-up

Status: **pending**. This record narrows verification to well-formed relevant-status expressions and ordinary status handling. It does not close the malformed-expression runtime boundary recorded in the parent gap.

## Scope and exclusions

The pre-existing Rust regression exercises `^418$` against 418, 200, and absent response status, alongside logged-rule-event decisions and rule retention. The public API is `Engine::load`, `Rules::transaction`, `Transaction::process_request_headers`, `Transaction::process_logging`, and `Transaction::audit_decision`. It also has repeated `SecAuditLogRelevantStatus`/logging-policy coverage elsewhere in `crates/modsec/tests/message_logging/rule_messages.rs` (see `relevant_only_uses_logged_rule_events_or_relevant_status`). These are Rust-side observations, not a fresh paired native execution.

Commands run for this record:

```sh
pkg-config --modversion modsecurity
# 3.0.17
cargo test -p modsec --test message_logging
```

The existing tests use in-memory configuration strings and synthetic `Request` values; they do not create a native/Rust matched pair of local temporary configuration files. No fresh native public-API client source, exact paired inputs, environment capture, or raw paired output was produced in this task. Consequently no native compatibility claim is made here.

## Boundary and held work

Held (not passed, completed, or compatible): fresh native/Rust public-API comparison for ordinary 200/403/500 statuses, matching and nonmatching valid selectors, repeated valid directives, and logging/storage observations using private local temporary files. In particular, effective audit decisions must be distinguished from whether automatic audit storage exists; the latter is tracked separately by T-2722. No external traffic or malformed-pattern native runtime was run. The latter remains explicitly unverified; a theoretical crash is not evidence and is not claimed.

No production change is justified by the available ordinary-scope evidence. Existing malformed Rust diagnostic behavior is retained.
