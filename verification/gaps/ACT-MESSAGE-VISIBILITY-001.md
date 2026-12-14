# ACT-MESSAGE-VISIBILITY-001 — SecAction tags without `msg`

- **Class/status:** semantic difference; implementation corrected, permanent regression present; independent confirmation pending.
- **Scope:** host-visible transaction `RuleMessage` records for matching SecActions; this is not a claim about backend logging output.
- **First observed:** Rust SHA `2b2721a6f70a06dc3c16d9ffc634994ce9eb57a6` (paired public report in PR #133 discussion comment [7709846685](https://github.com/ADD-SP/modsec/pull/133#issuecomment-7709846685)); diagnosis used the report's three independent synthetic fruit-tag transactions.

## Paired observation

The report states local, unmodified ModSecurity v3.0.17 was queried through its public C++ API. Each transaction used `GET /` and a tag-only SecAction (id 9003, default fruit tag). Native `Transaction::m_rulesMessages` contained no record; Rust `Transaction::messages()` contained one (`msg=None`, default tag). The other two rules in each transaction, explicit `log` + message and explicit `nolog` + message, agreed: explicit-log message visible, nolog message omitted; rule with message and default logging visible. Both returned Continue. Counts were native 2 versus Rust 3. This distinguishes public transaction records from diagnostic stderr: stderr is not evidence of a host-visible record.

The report gives the following native replay command, using installed pkg-config ModSecurity 3.0.17 and no source/library patch, custom sink, or external traffic:

```sh
c++ -std=c++17 /tmp/secaction.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/secaction && /tmp/secaction
```

Original harness and raw output were reported as artifacts `9eb316b0-1286-4682-9e39-3cabde65d1c7` (T-147 report). They are not currently accessible from this task's artifact store; exact original rule text and raw transcript therefore cannot be independently transcribed here. Preserve that limitation rather than infer them from stderr. Original reported scope is three synthetic independent transactions only, not general compatibility.

## Minimal distinguishing case and correction

```apache
SecRuleEngine On
SecAction "id:9003,phase:1,pass,tag:'fruit:red'"
```

Expected on the public transaction-message API: Continue and no message records (native report); tag metadata alone does not create a host-visible message. Rust now omits SecAction-derived records when the effective `msg` action is absent. An explicitly present empty `msg` remains distinct and yields a record with `message=Some("")`; an explicit non-empty message remains visible subject to existing `log`/`nolog` behavior. SecRule behavior and metadata/action processing are not suppressed. Permanent Rust regression `message_list_excludes_tag_only_and_empty_message_records_but_keeps_later_messages` covers tag-only, explicit empty msg, and later non-empty msg in order; `unconditional_actions_publish_metadata_and_respect_nolog_in_source_order` covers explicit/default logging and nolog.

## Reproduction and limits

Rust regression command:

```sh
cargo test --locked -p modsec --test rule_messages message_list_excludes_tag_only_and_empty_message_records_but_keeps_later_messages
cargo test --locked -p modsec --test rule_messages unconditional_actions_publish_metadata_and_respect_nolog_in_source_order
```

The historical paired native result is at original SHA above, not a fresh run at this fix. No claim is made about logging backend callbacks, stderr, empty-message native behavior, other SecAction action combinations, or other transaction phases. The current fix has not been independently replayed against native in this record. Root cause: unconditional SecAction evaluation built a `RuleMessage` from action metadata even when no `msg` action existed; the host API thereby exposed tags as an unsolicited message record. Correction gates only record creation on `msg` presence while preserving empty `msg` and existing action semantics.
