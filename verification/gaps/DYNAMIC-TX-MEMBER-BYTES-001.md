# Dynamic TX member bytes (DYNAMIC-TX-MEMBER-BYTES-001)

- Category: semantic difference
- Status: implementation added; independent mainline confirmation and closure pending
- Scope: rule-time TX assignments whose member name is resolved from a matched argument name
- Discovery revision: `0f8b0c69a91bc44e215c2b8bf6cca96e69818f3c`
- Evidence: artifact `8f8f14d2-9297-405f-985c-45c26a9ac45a` (reported native stream ID 135 BODY failure)

## Minimized benign reproduction

The reported counterexample was an invalid TX variable-name error at the resolved member `paramcounter_ARGS_NAMES` with a nonprinting byte in that name. The original artifact is not included in this repository. The pre-fix state validator reproduces the rejection in the permanent state-level regression: temporarily restoring the previous assignment-name normalizer makes `cargo test -p modsec --lib resolved_tx_member_accepts_nonprinting_synthetic_label` fail with `InvalidName("paramcounter_ARGS_NAMES\\u{1}")`. This reduced safe public-rule input exercises the condition without external traffic:

```apache
SecRule ARGS_NAMES "@rx ." "id:98194,phase:1,pass,nolog,setvar:tx.%{MATCHED_VAR}=saved"
SecRule TX "@contains saved" "id:98195,phase:1,pass,nolog,setvar:tx.observed=yes"
```

Use one argument whose name is `b"label\\x01"` and value is `b"x"`. The permanent public-rule regression is `readback::transaction::macro_resolved_tx_label_with_control_byte_is_visible_to_later_rule` in `crates/modsec/tests/request_count.rs`. It asserts that a later rule writes `TX.observed=yes` and that public TX readback retains the exact control-byte member and value. The state test independently covers and reproduces the prior validator rejection.

## Fix and limits

Resolved dynamic TX member names are retained as their Rust string bytes and normalized for case without applying the static/host name grammar. The boundary is intentionally limited to resolved assignment members. Static selector/literal grammar and host `tx_get` validation remain strict; the host getter rejects the control-byte label. This does not claim support for invalid UTF-8 names: input name handling still requires the existing UTF-8 representation. No unrelated selectors or same-rule ENV behavior are changed.

The regression is local and synthetic; no live services or external requests were used. Independent comparison against pristine v3.0.17 remains pending.
