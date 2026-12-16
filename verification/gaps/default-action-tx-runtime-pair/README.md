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

### Re-run provenance for review #6363023244

Repeated the paired physical-fixture trial from clean task checkpoint `742930d09d62de64459b7a2d370707406e551584` (worktree clean before execution). Rust client source at that revision is `crates/modsec/examples/default_action_tx_pair.rs`, SHA-256 `fe182374ed2d0d564cfb85f8d2f253f764fe412e55d3b6162c52d59db466993f`; native client `native.cpp`, SHA-256 `4b2e7193ab2b080fda6daf903643a3b1996e60fd644fb0951bd666fc5c239704`; shared `rules.conf`, SHA-256 `8a76e7e8e22f9f15efa9dfb1dd6d7cffb39fd3c5a4e8ae08a24fa07d681043fe`. Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `g++` as invoked below; local `pkg-config --modversion modsecurity` returned `3.0.17`, and `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 was `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

Exact rerun commands (outputs captured to `/tmp/t1401-{native,rust}.raw.txt`):

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/default-action-tx-runtime-pair/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/default-action-native
/tmp/default-action-native verification/gaps/default-action-tx-runtime-pair/rules.conf > /tmp/t1401-native.raw.txt 2>&1
cargo run -p modsec --locked --example default_action_tx_pair -- verification/gaps/default-action-tx-runtime-pair/rules.conf > /tmp/t1401-rust.raw.txt 2>&1
```

The committed copies `native.rerun.raw.txt` and `rust.rerun.raw.txt` preserve both complete raw outputs; SHA-256 respectively `96b9312b5af9f4a578e98a6d5bd5cc9581b84db7c7afa3729933d1fb6337043e` and `97fbf523bc893fed0a79a51c2394a3c1251009a21e7dc87c06cc62f426088534`. The observable POST/GET results, TX reads, messages and ordering agree as described above. This trial identifies the Rust client source as present at the exact starting revision, rather than attributing a later evidence commit to the executed client.

## 中文摘要

引擎通过普通运行时 RHS 支持 `SecDefaultAction` 中的 TX 宏，并将其按事务状态求值。上文命令对同一物理配置分别运行未修改的 v3.0.17 公共 API C++ 客户端与 Rust 公共 API 示例。POST 事务中匹配 SecRule 将 `TX.seed` 设为 pear，随后 SecAction 继承默认赋值；普通后续规则读取 TX.copy 并记录消息。GET 新事务中无 seed，观测到空值。两端加载结果、阶段结果、后续读值及消息内容/顺序一致。原始结果保留在本目录。范围仅限所测合成用例，不构成对任意表达式或完整兼容性的声明。

复核证据（#6363023244）：已从干净检查点 `742930d09d62de64459b7a2d370707406e551584` 重跑。Rust/C++ 客户端、共享物理配置的 SHA-256、`rustc 1.100.1`、`cargo 1.100.1`、本地 ModSecurity `3.0.17`、源归档 SHA、精确命令和完整原始输出均记录于本节及 `*.rerun.raw.txt`。重跑结果仍一致；不扩展至未测表达式。
