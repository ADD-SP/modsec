# ACT-MESSAGE-VISIBILITY-001 — SecAction tags without `msg`

- **Class/status:** semantic difference; corrected in PR #141; permanent regression present; independent confirmation of the fix pending.
- **Scope:** host-visible transaction message records for unconditional SecActions. Does not assert parity for backend logger callbacks/stderr.
- **First observed:** Rust SHA `2b2721a6f70a06dc3c16d9ffc634994ce9eb57a6`; public #133 observation [comment 7709846685](https://github.com/ADD-SP/modsec/pull/133#issuecomment-7709846685), original paired report artifact `9eb316b0-1286-4682-9e39-3cabde65d1c7` (SHA-256 `c5c228fad09ba4557b1cce50f9ef9f66d4f88151fc30bd3ba554d9d7891740aa`).

## Original reproducer and paired observations

The report's complete shared rules were:

```apache
SecRuleEngine On
SecAction "id:9001,phase:1,pass,log,msg:'logged label',tag:'alpha',tag:'beta'"
SecAction "id:9002,phase:1,pass,nolog,msg:'hidden label',tag:'hidden'"
SecAction "id:9003,phase:1,pass,tag:'default tag'"
SecAction "id:9004,phase:1,pass,msg:'default string label'"
```

Each side loaded these rules once, reused the ruleset for three independent transactions in order `GET /probe`, `POST /probe`, `GET /probe`, and processed request headers. Native used `Transaction::processURI("/probe", method, "1.1")` then `processRequestHeaders()`; Rust used `RuleSet::transaction(Request::with_uri(...))` then `process_request_headers()`. All six transactions continued. Native `RulesSet::load` returned 4. On **each** transaction native `m_rulesMessages` was exactly two ordered records (9001, 9004); Rust `Transaction::messages()` was three ordered records (9001, 9003, 9004). Native's 9001 record had message `logged label`, tags `alpha,beta`; its 9004 record had `default string label`, no tags. Rust exposed matching message/tag values plus the extra 9003 record (`msg=None`, tag `default tag`). Both omitted 9002 (`nolog`). Therefore tags alone, not default/explicit logging or general tag visibility, caused the extra host-visible Rust record. Empty `msg` was not part of this original case.

Recorded invocations (from the report):

```sh
# Rust consumer, from /tmp/study/rust
cargo run --locked --offline
# C++ consumer, linked against installed pkg-config ModSecurity
g++ -std=c++17 $(pkg-config --cflags modsecurity) /tmp/study/cpp_consumer.cpp -o /tmp/study/cpp_consumer $(pkg-config --libs modsecurity) && /tmp/study/cpp_consumer
```

Environment: pkg-config ModSecurity 3.0.17; official source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; Rust checkout SHA above. The report states no library/source patch, custom sink, or external request. The raw output records per-transaction counts `Rust=3`, `C++=2`, outcomes `Continue`/header return 1, and ordered records as above. Native stderr separately contained “Server log callback is not set” plus warnings for its two actual records; that stderr is **not** used to infer the transaction list. Native `m_rulesMessages` is the public observation used by the report. Nondeterministic unique IDs and stderr warnings were not compared. The report's source/output artifacts were `9eb316b0-1286-4682-9e39-3cabde65d1c7` and `7c16417b-a07f-4cd1-ba07-1071e8410239`; exact source artifact is no longer accessible here, so the recorded commands and observations are preserved as reported rather than claimed as a fresh replay.

## Minimal distinction and fix

```apache
SecRuleEngine On
SecAction "id:9003,phase:1,pass,tag:'fruit:red'"
```

The reported native public transaction list has no record for this case; old Rust emitted one with `msg=None`. The correction gates **record creation only** on presence of the `msg` action for unconditional (`RuleCondition::Always`) actions. It preserves action execution, tag metadata on records that do exist, `rule.log`, explicit empty `msg` as `Some("")`, and conditional SecRule handling. In particular, an empty-but-explicit message still produces a record; absence of `msg` does not. Explicit `log` and implicit/default logging with nonempty `msg` remain visible, while `nolog` suppresses the message record.

Permanent regression: `crates/modsec/tests/rule_messages.rs`, `message_list_excludes_tag_only_and_empty_message_records_but_keeps_later_messages` and `unconditional_actions_publish_metadata_and_respect_nolog_in_source_order`. Commands:

```sh
cargo test --locked -p modsec --test rule_messages message_list_excludes_tag_only_and_empty_message_records_but_keeps_later_messages
cargo test --locked -p modsec --test rule_messages unconditional_actions_publish_metadata_and_respect_nolog_in_source_order
```

The focused regression distinguishes tag-only from explicit empty `msg`, preserves a later message's order, and checks logging controls. Full PR checks are reported on PR #141. The original 4-action / 3-transaction evidence is retained separately above; the minimal case does not replace it.

## Limits / remaining evidence

Historical paired observations were on the original Rust SHA, not a fresh pair at the fix head. The original paired report did not test empty-message native semantics; Rust regression proves its implementation distinction, not native parity for empty `msg`. A follow-up native probe compiled against installed pkg-config ModSecurity 3.0.17 using synthetic labels. With tag-only SecActions both with and without explicit `log`, followed by a nonempty `msg`/tag action and an `nolog` message, native loaded 5 actions and exposed only the nonempty message (line 5, `save=1`, one tag); output: `load=5`, `uri=1 headers=1 count=1`, then `5 msg="fruit label" save=1 tags=1`. The probe invoked public `RulesSet::load`, `Transaction::processURI`, `processRequestHeaders`, and observed `m_rulesMessages`, as in the original public consumer. Command: `g++ -std=c++17 $(pkg-config --cflags modsecurity) /tmp/probe.cpp -o /tmp/probe $(pkg-config --libs modsecurity) && /tmp/probe 2>/dev/null`. Adding explicit empty `msg:''` made `RulesSet::load` return `-1` (zero records), so this runtime does not establish native empty-message behavior. Version command: `pkg-config --modversion modsecurity` => `3.0.17`. No source patch, external traffic, or stderr inference was used. No fresh Rust/native pair was run at the fix SHA. Scope remains host-visible transaction records for these SecActions; no claim about logger callbacks, other action types/phases, or full compatibility. The original paired report and its outputs remain the evidence on the old Rust SHA.
