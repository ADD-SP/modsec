# ACT-MESSAGE-VISIBILITY-001 — SecAction tags without `msg`

- **Class/status:** historical semantic difference, repaired by later fixes; current bounded author-side reconciliation found no difference. **Independent confirmation pending**; not closed. See the T-2674 follow-up below. Earlier open/acceptance statements are historical.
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

## Current native/Rust replay and remaining limits

The exact executable paired replay source is `verification/reference-regression/act-message-visibility.cpp`; it contains literal original rules, the minimal case and control variants. The installed, unmodified native runtime reports pkg-config ModSecurity 3.0.17; Rust uses this PR checkout. Native source archive SHA-256: `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. No native source patch, custom logging sink, external traffic, or stderr inference was used.

Exact native command:

```sh
g++ -std=c++17 verification/reference-regression/act-message-visibility.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/act-message-probe
/tmp/act-message-probe 2>/tmp/act-message-stderr
```

Native stdout:

```text
original load=4 uri=1 headers=1 messages=2 [msg=logged label tags=2] [msg=default string label tags=0]
minimal load=1 uri=1 headers=1 messages=0
nonempty-msg-no-log load=1 uri=1 headers=1 messages=1 [msg=fruit label tags=1]
explicit-log load=1 uri=1 headers=1 messages=0
default-log load=1 uri=1 headers=1 messages=0
empty-msg load=-1 parser_error=Rules error. File: <<reference missing or not informed>>. Line: 2. Column: 39. syntax error, unexpected ","
```

The original four-action reproducer was rerun via both public transaction interfaces. Native exposes the two records shown above. Rust regression `act_message_visibility_original_four_action_case` checks records 9001 then 9004, source order, tags/messages and Continue for three independent GET/POST/GET transactions. The focused Rust tag-only / empty-message regression and command are:

```sh
cargo test --locked -p modsec --test rule_messages act_message_visibility_original_four_action_case -- --nocapture
cargo test --locked -p modsec --test rule_messages message_list_excludes_tag_only_and_empty_message_records_but_keeps_later_messages -- --nocapture
```

Both passed (one test each). Native explicitly confirmed that tag-only, explicit `log` without `msg`, and inherited/default `log` without `msg` create no transaction message; a nonempty `msg` is visible both without an explicit log action and with the original explicit log. Empty `msg:''` differs: native rejects the ruleset at load with the syntax error above, while Rust accepts and records `Some("")`. Thus empty-message load parity remains unresolved; the Rust regression is not evidence of native acceptance. Native stderr contains server logger callback warnings; transaction `m_rulesMessages`, not stderr, is the observed record list. These findings are bounded to the listed SecAction cases, not logger callback parity or general action behavior. Retain the historical first-observed Rust SHA and original public #133 case above.

## Explicit-empty follow-up (T-178)

The exact native probe above was rerun against the current main checkout's installed unmodified v3.0.17: `empty-msg load=-1` with `syntax error, unexpected ","`; the tag-only, absent-msg explicit/default-log controls load and expose no transaction message, while nonempty `msg` remains visible. Consequently Rust `SecAction msg:''` acceptance was the incompatible behavior. Compiler validation now rejects an explicitly empty SecAction message; absence remains distinct and does not create a message record. Whitespace-only (`msg:' '`) and ordinary nonempty values remain accepted and preserved. The SecAction rule-message regression keeps tag-only absence separate from load rejection and verifies order and message values. SecRule behavior was not changed; analogous SecRule empty-message behavior was not promoted to a shared root cause. Evidence and scope remain limited to the listed SecAction cases; status stays open until integration recheck.

Commands: native probe as above; `cargo test --locked -p modsec --test rule_messages`; `cargo test --workspace --locked`; `cargo build --workspace --locked`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo +nightly fmt --all -- --check`. Installed rustc is 1.100.1; explicit `cargo +stable` was unavailable, so build/test/clippy used that installed stable compiler. Tests, build, and Clippy passed; formatting was applied and rechecked.

## `log` / `nolog` source-order compatibility confirmation (T-467 / PR #284)

A fresh public-API probe against the installed, unmodified ModSecurity 3.0.17 used one synthetic unconditional `SecAction` with the same ordinary message (`fruit label`), varied only action order, loaded each ruleset, and inspected `Transaction::m_rulesMessages` after a synthetic `GET /probe` request. It used no custom logger or external destination. Exact native outcomes:

| Actions in source order | Load | Transaction message records |
| --- | ---: | ---: |
| `log,nolog` | 1 | 0 |
| `nolog,log` | 1 | 1 (`fruit label`) |
| `log,nolog,log` | 1 | 1 (`fruit label`) |
| `nolog,log,nolog` | 1 | 0 |
| `log,log` | 1 | 1 (`fruit label`) |
| `nolog,nolog` | 1 | 0 |

Reproduction used a temporary C++ probe linked with `$(pkg-config --cflags --libs modsecurity)` (`pkg-config --modversion modsecurity` reported `3.0.17`); the observable was the public transaction message list, not stderr. This confirms last-action-wins visibility for the tested `log`/`nolog` sequences. PR #284's Rust regression covers these sequences alongside defaults, neighboring actions, and independent transactions; native evidence is limited to the listed ordinary `SecAction` cases and does not establish backend logger or audit-log parity.

## Current bounded reconciliation (T-2674)

At baseline `dd33f44312c7eb75878142b81898e922a3695c55`, explicit literal-empty
SecAction/SecRule messages already reject. The historical remaining admission
claim is stale after `426992a6310e3f39183c0463857cb925a46c8578` and
`533ab71bdeab6590fb2de8fb5c2ab3f21b312a7a`; no new production fix was needed.
Fresh pristine v3.0.17/public Rust pairing covers 24 ordinary configs, memory/file
loading (48 paired loads), and 108 accepted fresh GET/HEAD/GET transactions.
Literal-empty final/nonfinal and bare-empty reject; absent/tag-only, nonempty,
one-space, runtime-empty and ordered logging controls agree, including surrounding
actions, native retained/callback and Rust retained/observer streams.

Exact inputs, executable sources, raw deterministic outputs, reproduction commands,
normalization and limitations: [English report](ACT-MESSAGE-VISIBILITY-001/reconcile/REPORT.md)
/ [Chinese report](ACT-MESSAGE-VISIBILITY-001/reconcile/REPORT.zh-CN.md).
Permanent regression: `cargo test -p modsec --test message_logging --locked empty_message_reconcile`.
No numeric framing or TX destination scope, unsafe/FFI production impact, broader
log/audit-byte parity, or acceptance claim. **Author exclusion evidence only;
independent confirmation remains pending.** Historical inputs/evidence remain above.
