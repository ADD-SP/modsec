# T-2429: escaped quote after a message macro

Status: fixed in the current task revision; author regression passes. Independent native comparison is limited to the prior public load-acceptance observation below.

The public v3.0.17 release archive `/opt/modsecurity-v3.0.17.tar.gz` has SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Its member `modsecurity-v3.0.17/test/test-cases/regression/misc-escaped-quote-after-macro-expansion.json` hashes to `f288559b85e9c01932d4ec40ee98c3c54fdfd3eafb8e9aff30187e6c45e2df90`, matching the extracted source file. The earlier `2fad...` digest identifies the filename string, not the JSON bytes.

Only declaration ordinal 4 was inspected. It contains ordinary inline rules and a local GET `/test` request; no file/environment resolution, hooks, network, credentials, or security action is involved. The rule uses `@unconditionalMatch` with `log,pass` and an unquoted message value containing a method macro followed by an escaped double quote. No request is sent to an external target.

Native v3.0.17 public `modsec-rules-check /tmp/t2429.conf` accepted the exact rules, reporting one loaded rule and `Test ok`. Rust public API load rejected the same rules with line 2 `invalid action list` (syntax). Regression command:

```sh
cargo test -p modsec --test message_logging escaped_quote_after_macro_does_not_truncate_unquoted_message --locked
```

The permanent test in `crates/modsec/tests/message_logging/dynamic_message.rs` asserts local `GET` pass/log and the expanded message `prefixGET\"suffix`. The implementation now treats a backslash and its following byte as a pair on the generic unquoted message-value path, rather than treating the escaped quote as the end of the action-list message. This is a grammar-level correction, not a fixture-specific exception. On task revision `89b658beabf699386e545f77e5a2d2a0231f82be`, `cargo test -p modsec --test message_logging escaped_quote_after_macro_does_not_truncate_unquoted_message --locked` passes (1 selected test; 187 filtered out). Native transaction log readback was not performed; native comparison is limited to public rule-load acceptance. Historical Rust reference commit `b89299cfadfd5285fc33b4433b5ee2bbbef4adfd` is available, but no separate historical-build run was completed by this author.

Root cause was the grammar's unquoted message token: the generic value path terminated on every quote regardless of a preceding escape. The regression checks preserved raw escaped-quote bytes in the message after local macro expansion. The author-side Rust check covers a single `GET` and one public message readback, not the full native transaction behavior; independent review should determine whether further paired evidence is needed before closing this Gap. Keep this record as a stable trace of the original difference and its bounded fix.
