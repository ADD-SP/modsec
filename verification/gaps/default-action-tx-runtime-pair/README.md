# SecDefaultAction runtime TX macro RHS paired reproduction

Synthetic local requests only; no instrumentation or external traffic. Exact shared physical rules are `rules.conf`. Native client `native.cpp` uses the public v3.0.17 API; Rust client is `crates/modsec/examples/default_action_tx_pair.rs` using public Engine, phase execution, `tx_get`, messages and Outcome. The native host is the unchanged locally installed ModSecurity 3.0.17 (`pkg-config --modversion modsecurity` => `3.0.17`); source archive identity per task provenance is SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Rust checkout/reproduction revision before evidence additions: `c5536651d931119797da7ea1b00445a6f1b4c890`.

Commands from repository root:

```sh
pkg-config --modversion modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz
 g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/default-action-tx-runtime-pair/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/default-action-native
/tmp/default-action-native verification/gaps/default-action-tx-runtime-pair/rules.conf > verification/gaps/default-action-tx-runtime-pair/native.raw.txt 2>&1
cargo run -p modsec --locked --example default_action_tx_pair -- verification/gaps/default-action-tx-runtime-pair/rules.conf > verification/gaps/default-action-tx-runtime-pair/rust.raw.txt 2>&1
```

The checked native output reports `load=3`, phase result 1 for POST and GET, then POST messages `action copy [pear] seed [pear]` and `rule copy [pear]`, GET message `action copy [] seed []`. Rust reports Continue, POST `copy=Some([112, 101, 97, 114])`, matching two messages; GET `copy=Some([])` and matching action message. Both trial fresh transactions use the same physical config. Ordinary SecRule match seeds pear before default assignment; SecAction also gets the inherited default; following ordinary reader sees copied pear. GET nonmatches seed rule but SecAction observes missing as empty, and default assignment creates empty copy. Message order and public reads agree. Existing integration tests separately cover nonmatching ordinary rules without SecAction, phase isolation, fresh transaction behavior, computed destination, malformed and unsupported targets.

Raw captures: `native.raw.txt` and `rust.raw.txt`. Native emits standard server warning logging (no callback), retained verbatim. Rust raw capture includes Cargo's invocation/build output. This is a bounded observation, not a claim about arbitrary RHS/destination syntax or full parity.

## 中文摘要

引擎通过普通运行时 RHS 支持 `SecDefaultAction` 中的 TX 宏，并将其按事务状态求值。上文命令对同一物理配置分别运行未修改的 v3.0.17 公共 API C++ 客户端与 Rust 公共 API 示例。POST 事务中匹配 SecRule 将 `TX.seed` 设为 pear，随后 SecAction 继承默认赋值；普通后续规则读取 TX.copy 并记录消息。GET 新事务中无 seed，观测到空值。两端加载结果、阶段结果、后续读值及消息内容/顺序一致。原始结果保留在本目录。范围仅限所测合成用例，不构成对任意表达式或完整兼容性的声明。
