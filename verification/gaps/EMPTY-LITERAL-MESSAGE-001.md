# EMPTY-LITERAL-MESSAGE-001 — Empty literal `msg` declarations

Category: compatibility difference. Scope: SecRule and SecAction load admission for a literal empty single-quoted `msg` argument. Status: fixed in this change; local native and Rust reproductions recorded below. The input is an ordinary local synthetic fruit-label rule; no traffic was sent.

## Reproduction and observations

Physical configuration (`/tmp/msg-empty.conf`, bytes are UTF-8):

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:993201,phase:1,pass,log,msg:''"
```

- Unmodified installed ModSecurity v3.0.17, verified with `pkg-config --modversion modsecurity` => `3.0.17`: `/usr/local/bin/modsec-rules-check /tmp/msg-empty.conf` rejects (`Loaded -1 rules`, line 3, `syntax error, unexpected end of file`, exit 255). This is load-time rejection; there is no rule execution or message/log effect.
- Original Rust implementation at discovery revision `0acdfbdfdde1b8d40b93e702baa5019db800317f` accepted the source: its SecRule compiler tested the raw argument for equality with the empty string before quote removal, so the literal `''` bypassed the check. The same flaw existed in SecAction. It could retain an empty message value. The current regression test exercises both declarations and verifies rejection with typed `LoadErrorKind::Syntax`.
- Fixed Rust behavior rejects the declarations with typed load errors. The diagnostic wording is not required to match native wording.

The minimum rule above is the discriminator: it differs from the accepted spelling only in the empty single-quoted `msg` value. The SecAction form below was separately checked because it shares action metadata parsing, but is not inferred from the SecRule result.

Reproduce native command:

```sh
pkg-config --modversion modsecurity
cat >/tmp/msg-empty.conf <<'CONFIG'
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:993201,phase:1,pass,log,msg:''"
CONFIG
modsec-rules-check /tmp/msg-empty.conf
```

Rust before/after reproduction uses this same configuration, written as a
string by the permanent public-API regression in
`crates/modsec/src/lib.rs::empty_literal_message_tests` (the generated
consumer is the test itself):

```sh
cargo test -p modsec --lib empty_literal_message_tests --locked
```

At the original discovery revision `0acdfbdfdde1b8d40b93e702baa5019db800317f`,
the raw-argument check ran before quote removal, so `msg:''` passed that check
for both rule kinds; this is confirmed by the original code, not a retained
pre-fix executable run. To reproduce there, check out that SHA and run a public
`Engine::load` consumer asserting the minimal rule is accepted. At fixed revision
`5eba6c651386c4f9a69ee7a6b7500ade7e8039b2`, the permanent regression has 2
passing tests and requires `LoadErrorKind::Syntax` for both. The native tool is the
unmodified installed v3.0.17 public rules checker, version confirmed above;
it rejects the identical SecRule physical config (exit 255, `Loaded -1 rules`,
EOF syntax diagnostic). Its SecAction probe has the same load rejection. These
are load-only observations, not execution comparisons.

Reproduce Rust checks from repository root:

```sh
cargo test -p modsec --lib empty_literal_message_tests
```

Executable Rust consumer/regression source: `crates/modsec/src/lib.rs`, module `empty_literal_message_tests`. It uses public `Engine::load`, checks rejected `SecRule` and `SecAction`, and verifies bare nonempty, quoted nonempty, whole-variable and mixed interpolated forms remain accepted. Current targeted result: 2 passed, 0 failed. Additional executable public-API consumer: `crates/modsec/tests/empty_message_behavior.rs`, run with `cargo test -p modsec --test empty_message_behavior --locked`; result 2 passed. It confirms a message that expands at runtime to empty remains accepted and observed as empty, `log` retains its matched message while `nolog` suppresses its message record, and repeated `msg` metadata uses the last value. This does not alter or claim semantics for missing-variable expansion; that existing empty expansion is only observed. Repeated updates and execution effects are Rust regressions, not native parity claims.

## Boundaries

This change validates the unquoted message content after the existing generated action parser has removed outer quotes; it does not special-case rule IDs or fixture text. Nonempty literal and interpolation syntax are preserved. It makes empty literal rejection consistent for SecRule and SecAction, which were both independently probed against the native tool. `msg:` (unquoted empty operand) remains a parser error. No load comparison involving trailing/nonfinal placement, memory/file sources, or SecAction execution is claimed. Existing update parsing, bare update operands and final-action punctuation recovery were not changed.
