# T-1367 retained request processor readback

Scope: `%{REQBODY_PROCESSOR}` and `%{REQBODY_PROCESSOR_ERROR}` in retained ordinary `logdata` only. No other body-error/message variables or ARGS are claimed.

The original supplied `verification/gaps/t1318/minimal-rust.conf` is preserved unchanged (SHA-256 `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`). Its exact-file native run is recorded in `original-native.{stdout,stderr}`; the exact-file Rust run is `original-rust.{stdout,stderr}`. Rust cannot load this original fixture because of its unsupported `INBOUND_DATA_ERROR` macro, so it yields no paired Rust transaction/logdata observations. These original-file runs are provenance/limitation evidence, not the paired logdata comparison.

The paired run uses the separately named augmented fixture `verification/gaps/t1318/processor-readback.conf`, SHA-256 `869cd8e8fdb4f01139048c1991807da7e7ad90630fe1d1ad798b1ee7193db101`. It preserves the six original synthetic cases (15/16/17-byte JSON fig/pear/peach, fresh equal/below controls, and text/plain control), POST `/fruit?q=plum`, Content-Type before exact Content-Length, and observations at phases 1, 2, and 5. The actual Rust `RuleMessage.logdata` and matching native `data` observations are retained in `verification/gaps/t1318/processor-readback-{rust,native}.{stdout,stderr}`. SHA-256 values:

```
a14683bc2085c52c827028791cf9a9e03c342d27ee52d7d5ce5d66d6ea938952  verification/gaps/t1318/processor-readback-rust.stdout
5cd90df2db30dba4cb0291cdd039d5f9deb77992a11edb263285066938925413  verification/gaps/t1318/processor-readback-rust.stderr
4a62fbc691d0e8b43e4d42a4d009df633f92f61fcbe9acac73b092481576ca2d  verification/gaps/t1318/processor-readback-native.stdout
40e01d1a6b0130d270e8751ca2bb591b13a365186ec55a1df88e88ccdf55097d  verification/gaps/t1318/processor-readback-native.stderr
```

Reproduction from repository root (native source is unmodified local v3.0.17 public C++17; library SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`):

```sh
cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/processor-readback.conf > /tmp/t1367-rust.stdout 2>/tmp/t1367-rust.stderr
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1367-native
/tmp/t1367-native verification/gaps/t1318/processor-readback.conf verification/gaps/t1318 > /tmp/t1367-native.stdout 2>/tmp/t1367-native.stderr
```

Observed in both raw clients: phase 1 before processing has JSON processor name and empty processor-error; after successful JSON processing (including equal/fresh controls), the value is literal `0`; over-cap JSON retains `JSON` with processor-error empty (distinct from the separate body-error value `1`); text/plain has empty processor name and processor-error `0`. Phase 5 displays the later state, including empty over-cap processor-error. These are direct retained logdata/data observations, not inferences from counts or status. This bounded paired observation does not establish full-fixture compatibility or behavior of other variables/processors/default limits. Existing body limits and true failure behavior are preserved. No external traffic or corpus used.
