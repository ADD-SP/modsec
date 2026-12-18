# EMPTY-LITERAL-MESSAGE-001 — Empty literal `msg` declarations

Category: compatibility difference. Scope: SecRule and SecAction load admission for a literal empty single-quoted `msg` argument. Status: fixed in this change; local native and Rust reproductions recorded below. The input is an ordinary local synthetic fruit-label rule; no traffic was sent.

## Reproduction and observations

Physical configuration (`/tmp/msg-empty.conf`, bytes are UTF-8):

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:993201,phase:1,pass,log,msg:''"
```

- Unmodified installed ModSecurity v3.0.17, verified with `pkg-config --modversion modsecurity` => `3.0.17`: `/usr/local/bin/modsec-rules-check /tmp/msg-empty.conf` rejects (`Loaded -1 rules`, line 3, `syntax error, unexpected end of file`, exit 255). This is load-time rejection; there is no rule execution or message/log effect.
- Original Rust implementation at PR parent `72832643f533af2ef773c1764be6fc6bbb8dab15` accepted the source in an external public-API consumer: it printed `ACCEPT` (exit 0). On the fixed tree the same consumer and source printed `REJECT: line 2: msg requires a non-empty value` (exit 2). Permanent regressions assert typed `LoadErrorKind::Syntax` rejection for SecRule and SecAction.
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

External Rust public-API consumer source (`/tmp/empty-msg-consumer/src/main.rs`):

```rust
use modsec::Engine;
fn main() {
 let config = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:993201,phase:1,pass,log,msg:''\"\n";
 match Engine.load(config) { Ok(_) => println!("ACCEPT"), Err(e) => { println!("REJECT: {e}"); std::process::exit(2); } }
}
```
Reproduce parent with `git worktree add --detach /tmp/modsec-before 72832643f533af2ef773c1764be6fc6bbb8dab15`, point consumer dependency to `/tmp/modsec-before/crates/modsec`, then run `(cd /tmp/empty-msg-consumer && cargo run --offline)`: `ACCEPT`, exit 0. Point to `/workspace/crates/modsec` and repeat: `REJECT: line 2: msg requires a non-empty value`, exit 2. Same consumer and physical source; actual before/after result.

Reproduce Rust checks from repository root:

```sh
cargo test -p modsec --lib empty_literal_message_tests
```

Executable Rust consumer/regression source: `crates/modsec/src/lib.rs`, module `empty_literal_message_tests`. It uses public `Engine::load`, checks rejected `SecRule` and `SecAction`, and verifies bare nonempty, quoted nonempty, whole-variable and mixed interpolated forms remain accepted. Current targeted result: 2 passed, 0 failed. Additional executable public-API consumer: `crates/modsec/tests/empty_message_behavior.rs`, run with `cargo test -p modsec --test empty_message_behavior --locked`; result 2 passed. It confirms a message that expands at runtime to empty remains accepted and observed as empty, `log` retains its matched message while `nolog` suppresses its message record, and repeated `msg` metadata uses the last value. This does not alter or claim semantics for missing-variable expansion; that existing empty expansion is only observed. Repeated updates and execution effects are Rust regressions, not native parity claims.

## Boundaries

This change validates the unquoted message content after the existing generated action parser has removed outer quotes; it does not special-case rule IDs or fixture text. Nonempty literal and interpolation syntax are preserved. It makes empty literal rejection consistent for SecRule and SecAction, which were both independently probed against the native tool. `msg:` (unquoted empty operand) remains a parser error. No load comparison involving trailing/nonfinal placement, memory/file sources, or SecAction execution is claimed. Existing update parsing, bare update operands and final-action punctuation recovery were not changed.

### Additional native placement probe

Using the same installed v3.0.17 `modsec-rules-check` public rules checker and local file configs, trailing empty `msg:''` (`id:993221,phase:1,pass,log,msg:''`) was rejected with exit 255, `Loaded -1 rules`, unexpected EOF. Nonfinal empty `msg:''` (`id:993222,phase:1,pass,msg:'',log`) was rejected with exit 255 and unexpected comma. The control nonfinal ordinary message (`msg:'ripe fruit',log`) loaded one rule, exit 0. Commands: `modsec-rules-check /tmp/msg-trailing.conf`, `modsec-rules-check /tmp/msg-nonfinal.conf`, `modsec-rules-check /tmp/msg-nonfinal-ordinary.conf`; files contain the shown rule lines under `SecRuleEngine On`. The command/checker is file-backed; no memory-source native API probe or SecAction execution probe was performed. The admission fix concerns parsed empty message metadata; this evidence does not assert placement-independent parser behavior.

## Current ordinary-control reconciliation (T-2674)

Fresh author pairing at baseline `dd33f44312c7eb75878142b81898e922a3695c55`
confirms literal-empty SecAction/SecRule rejection for final/nonfinal placements
through both memory and file APIs, alongside accepted controls and retained/callback
message delivery. See [the exact bounded report](ACT-MESSAGE-VISIBILITY-001/reconcile/REPORT.md).
This supplements, not replaces, historical evidence. Independent confirmation
remains pending; no general syntax or rendered-log parity is inferred.
