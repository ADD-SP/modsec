# T2457: unquoted escaped quote in `logdata`

- **Category/status:** confirmed loading semantic difference; repaired in this PR, pending independent native recheck.
- **Detected at:** `8854e70f6fe993b22d3d6f8888bc22ea8b1af801`.
- **Scope:** ordinary rule action-list parsing, where unquoted `msg` contains a macro and an escaped double quote, followed by unquoted `logdata` with a macro and escaped double quote.
- **Native reference:** unmodified ModSecurity v3.0.17, source/build details and original raw outputs in evidence artifact `fa9a8b0b-7f87-462b-aeec-3158b500eee6` (SHA-256 `1447a35101e78820a524d90080c0dfb21d2b1afd70851eca7e385dd89ebb1136`), report `evidence/README.md`, fixture `evidence/macro-middle.conf`.

## Reproducer

```apache
SecRuleEngine On
SecAuditEngine Off
SecRule REQUEST_METHOD "@streq HEAD" "id:895202,phase:1,pass,log,msg:harvest%{REQUEST_METHOD}\"basket,logdata:crate%{REQUEST_METHOD}\"label"
```

Input request: `HEAD /orchard-labels`, with the fixture's HTTP/1.1 and fruit.invalid host settings. At the detected SHA the Rust loader rejected the line with `invalid action list` (line 4 in the full five-rule fixture); native v3.0.17 accepted and loaded five rules. These outcomes are recorded in `macro-middle-rust.out`, `macro-middle-native.out`, and `normalized.json` in the cited artifact.

## Fix and regression

Action-list parsing now recognizes a bare `logdata` argument through its escaped byte pairs, without changing ordinary bare action-value parsing. Permanent regression: `crates/modsec/tests/message_logging/escaped_quote_logdata.rs::unquoted_macro_message_and_escaped_logdata_load_and_expand`; it asserts successful loading, message delivery and macro expansion to `harvestHEAD\\\"basket` and `crateHEAD\\\"label`.

Reproduction command for the regression:

```sh
cargo test --locked -p modsec --test message_logging unquoted_macro_message_and_escaped_logdata_load_and_expand
```

## Limits

The native comparison is the original independent local synthetic probe at the detected revision, not a run of this patched source against native. The paired evidence did not establish complete action-list syntax parity or enumerate other logdata quoting forms. This record does not claim a full native recheck of the implementation. The parser change is limited to the `logdata` action and preserves existing behavior of unrelated action values; existing escaped-quote logdata and message tests remain applicable.
