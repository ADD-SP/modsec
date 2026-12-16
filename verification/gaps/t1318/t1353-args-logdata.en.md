# T-1353: retained request-argument logdata

## Scope and fixture

This record isolates the T-1353 keyed `%{ARGS:...}` projection into retained ordinary rule logdata. It does not modify the shared T-1318 or T-1347 reproduction. The original reduced configuration `minimal-rust.conf` was read unchanged by the native and Rust clients; its SHA-256 is `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`.

For each fresh transaction both clients issue synthetic `POST /fruit?q=plum HTTP/1.1` with equal `Content-Type` and `Content-Length`. Cases are application/json apple (17 bytes), pear (16), fig (15), fresh pear (16), and fresh text/plain pear (16). Only request headers, request body and logging run; there are no connection or response calls. The config explicitly selects JSON in phase 1 and records delimited `ARGS:json.fruit` and `ARGS:q` in a phase-2 message.

## Public observations

The unmodified public ModSecurity v3.0.17 client reads `tx.m_rulesMessages[].m_data`; the Rust client reads retained `RuleMessage::logdata`. Both clients retain the actual phase-2 logdata for rule 1318102. In the paired output, `q=plum` is present for all cases; selected JSON pear and fig values are retained, while the over-cap apple and unselected plain-text pear fruit values are empty. The fresh pear reproduces pear, demonstrating transaction reset. The native output also reports `processor=JSON` where Rust's processor projection is empty; this unrelated discrepancy remains unresolved. This bounded result does not claim full logdata parity.

## Sources, inputs, commands

- Native source: `args-logdata-native.cpp`; Rust source: `crates/modsec/examples/t1353_args_logdata.rs`.
- Raw direct-client outputs: `args-logdata-native.stdout`, `args-logdata-native.stderr`, `args-logdata-rust.stdout`, `args-logdata-rust.stderr`.
- Environment: `args-logdata-environment.txt`.
- Both clients use the same physical `verification/gaps/t1318/minimal-rust.conf` and the same ordered synthetic inputs above. Native build uses `g++ -std=c++17 -Wall -Wextra -Werror ... $(pkg-config --cflags --libs modsecurity)`; run command and exact invocation are retained in the environment record.
- Rust reproduction: `cargo run -p modsec --example t1353_args_logdata --locked -- verification/gaps/t1318/minimal-rust.conf`.

Original and minimized T-1318 fixture history remains in `README.en.md`; T-1347's separate `INBOUND_DATA_ERROR` evidence remains there too. Neither record is replaced by this focused follow-up.
