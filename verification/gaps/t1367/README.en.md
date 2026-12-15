# T-1367 retained request processor readback

Scope: `%{REQBODY_PROCESSOR}` and `%{REQBODY_PROCESSOR_ERROR}` in ordinary retained `logdata`; unrelated body-error message variables and ARGS are excluded. Reproducer source is the existing T-1318 fixture `verification/gaps/t1318/minimal-rust.conf`, SHA-256 `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`. It has 1024 total and 16 no-files limits; six ordinary POST cases (JSON fig/pear/peach at 15/16/17 bytes, fresh equal/below transactions, and text/plain over-cap control); URI `/fruit?q=plum`; Content-Type precedes exact Content-Length; phases 1,2,5. Inputs, rules, clients, and raw outputs are retained in the adjacent T-1318 evidence and this directory.

Commands from repository root (native client built from supplied unmodified `native.cpp`; local installed ModSecurity v3.0.17):

```sh
sha256sum verification/gaps/t1318/minimal-rust.conf
cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf > /tmp/t1367-rust.out 2>/tmp/t1367-rust.err
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1367-native
/tmp/t1367-native verification/gaps/t1318/minimal-rust.conf /opt/tasks/T-1318/verification/gaps/t1318 > /tmp/t1367-native.out 2>/tmp/t1367-native.err
```

Native phase-2 snapshots measured processor `JSON` and processor-error `0` for below/equal/fresh equal/fresh below. Over-cap JSON retained processor `JSON`, processor-error present empty, and distinct body-error value `1`; text/plain over-cap had empty processor and processor-error `0`. Phase 1 Rust regression independently asserts selected processor `JSON` with processor-error unset (empty), then phase 2 asserts `JSON|0`. Rust client reports phase outcomes and body state, but does not print its `RuleMessage.logdata`; the focused Rust regression is the direct readback assertion. Therefore this run does not claim paired `.logdata` observation for Rust or compatibility of every snapshot field. The distinction was explicitly compared against native, not inferred from count/status. Native host API calls all returned 1 without intervention; Rust phases continued without rejection. No automatic policy change is implied.

Raw command outputs and their SHA-256 values are adjacent. Fixture provenance, input bodies, native source, and original paired fixture observations remain under the T-1318 directory. This report is scoped evidence, not a claim of full fixture compatibility or coverage of other processors/default limits.
