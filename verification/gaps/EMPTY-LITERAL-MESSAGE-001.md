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

Reproduce native command:

```sh
pkg-config --modversion modsecurity
cat >/tmp/msg-empty.conf <<'CONFIG'
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:993201,phase:1,pass,log,msg:''"
CONFIG
modsec-rules-check /tmp/msg-empty.conf
```

Reproduce Rust checks from repository root:

```sh
cargo test -p modsec --lib empty_literal_message_tests
```

Executable Rust consumer/regression source: `crates/modsec/src/lib.rs`, module `empty_literal_message_tests`. It uses the public `Engine::load` API, checks rejected `SecRule` and `SecAction`, and checks ordinary nonempty, whole-variable, and mixed interpolated messages remain accepted. Current test result: 2 passed, 0 failed. Before the fix the original rule and action cases were accepted (confirmed by the original code path; no before-fix binary was retained).

## Boundaries

This change validates the unquoted message content after the existing generated action parser has removed outer quotes; it does not special-case rule IDs or fixture text. Nonempty literal and interpolation syntax are preserved. It makes empty literal rejection consistent for SecRule and SecAction, which were both independently probed against the same native tool. `msg:` (unquoted empty operand) remains a parser error. Repeated metadata updates, nolog/log effects, message runtime expansion to empty, and interactions with target updates/file sources were not independently compared in this probe and are not claimed here. Existing update parsing and final-action punctuation recovery were not changed.
