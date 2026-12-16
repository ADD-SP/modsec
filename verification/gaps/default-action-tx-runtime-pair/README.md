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

### Paired ordinary-rule inherited-default assertion (review #6363065344)

Extended the same physical fixture so its matching seed `SecRule` also inherits the macro-backed `SecDefaultAction` `msg`. This distinguishes the ordinary-rule path from the `SecAction` path: native output and Rust public messages both include ordinary rule `1:default copy [pear]`, followed by SecAction rule 2 and the later TX reader rule 3 (`rule copy [pear]`). The subsequent TX reader proves the inherited default assignment remains observable in the transaction. GET remains a fresh nonmatching transaction and emits only the SecAction message with empty TX values. No ordering inference is made; rules are declared in fixture order and both clients observe that order.

This trial was executed on workspace source checkpoint `ac5e9d2a86d1b3953f6e737f97da4e64f1243e65` before the fixture/evidence edit. Fixture SHA-256: `546010bea4f89a5c66da41c97f451d23d0d223973f815a031e38f8b5e1577831`; Rust client `crates/modsec/examples/default_action_tx_pair.rs` SHA-256 `fe182374ed2d0d564cfb85f8d2f253f764fe412e55d3b6162c52d59db466993f`; native client `native.cpp` SHA-256 `4b2e7193ab2b080fda6daf903643a3b1996e60fd644fb0951bd666fc5c239704`. Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, Cargo `1.100.1 (3acc79c0c 2026-11-05)`, native ModSecurity `3.0.17`; source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

Exact commands from repository root:

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/default-action-tx-runtime-pair/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/default-action-native
/tmp/default-action-native verification/gaps/default-action-tx-runtime-pair/rules.conf > /tmp/t1401-native-paired-rule.raw.txt 2>&1
cargo run -p modsec --locked --example default_action_tx_pair -- verification/gaps/default-action-tx-runtime-pair/rules.conf > /tmp/t1401-rust-paired-rule.raw.txt 2>&1
```

Complete raw outputs are committed as `native.ordinary-rule.raw.txt` (SHA-256 `b0c7e0bacf890fb3cd736920d7d674e4c6d1e4160780ed5f6b033e8dc757a118`) and `rust.ordinary-rule.raw.txt` (SHA-256 `347892e108bdcfc2b7a9fbfbec6a307adcf896a57efb7d5e7785176bedf635b3`). Native transaction message order and Rust messages agree for both methods; Rust exposes `TX.copy` as `pear` and empty respectively. Native runtime logs show inherited ordinary rule message and later reader match. This remains a bounded synthetic comparison.

### 普通规则继承默认动作的配对断言（审查 #6363065344）

扩展同一物理配置：匹配的种子 `SecRule` 也继承含宏的 `SecDefaultAction` 消息。这样可区分普通规则路径与 `SecAction` 路径：原生输出和 Rust 公共消息均依次包含普通规则 `1:default copy [pear]`、SecAction 规则 2，以及后续 TX 读取规则 3（`rule copy [pear]`）。后续 TX 读取证明继承默认赋值在事务中可观察。GET 是新的非匹配事务，仅产生空 TX 值的 SecAction 消息。规则按配置声明顺序排列，不对默认/显式动作的内部顺序作推断。

本次试验在修改夹具/证据前的工作区检查点 `ac5e9d2a86d1b3953f6e737f97da4e64f1243e65` 执行。夹具 SHA-256 为 `546010bea4f89a5c66da41c97f451d23d0d223973f815a031e38f8b5e1577831`；Rust 客户端 SHA-256 为 `fe182374ed2d0d564cfb85f8d2f253f764fe412e55d3b6162c52d59db466993f`；原生客户端 SHA-256 为 `4b2e7193ab2b080fda6daf903643a3b1996e60fd644fb0951bd666fc5c239704`. 工具链、命令和归档版本与摘要见上文。完整原始输出及其摘要均已提交。结果仅适用于此合成对照。

### Paired computed-destination assertion (review #6363120424)

The shared fixture now also tests an ordinary matching rule with `setvar:TX.%{TX.seed}=plum`, after rule 1 establishes `TX.seed=pear`; following ordinary rule 5 matches `TX:pear` and emits `computed destination [plum]`. This specifically measures runtime expansion in the destination name, independently of the RHS-copy case. Both native and Rust public-API runs on the same physical file load five rules. POST messages/read behavior agree: ordinary inherited-default messages for rules 1 and 4, action rule 2, TX.copy reader rule 3, computed TX.pear reader rule 5, in declaration order. Fresh GET emits only action rule 2 with empty values. No default-versus-explicit ordering inference is made.

This run used the current source checkout before this evidence-only README edit; shared config SHA-256 `c3833576b9b090fa16c9951b05759c9f42282e18a118433a923daa7c66a24d30`. Native/Rust clients are public-API clients cited above (SHA-256 `4b2e7193ab2b080fda6daf903643a3b1996e60fd644fb0951bd666fc5c239704` and `fe182374ed2d0d564cfb85f8d2f253f764fe412e55d3b6162c52d59db466993f`). Environment: `rustc 1.100.1 (20ddd0171 2026-11-25)`, Cargo `1.100.1 (3acc79c0c 2026-11-05)`, `pkg-config --modversion modsecurity` = `3.0.17`; source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

Exact commands from repository root:

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/default-action-tx-runtime-pair/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/default-action-native
/tmp/default-action-native verification/gaps/default-action-tx-runtime-pair/rules.conf > verification/gaps/default-action-tx-runtime-pair/native.computed.raw.txt 2>&1
cargo run -p modsec --locked --example default_action_tx_pair -- verification/gaps/default-action-tx-runtime-pair/rules.conf > verification/gaps/default-action-tx-runtime-pair/rust.computed.raw.txt 2>&1
```

Complete raw outputs: `native.computed.raw.txt` SHA-256 `9e2e034eba3ff71b86464bab2da9bb127000783b19d3e76877f79c3b11344466`; `rust.computed.raw.txt` SHA-256 `32e7063b4795ef3fdd45a179cc889ea1961f7d99a2d4c25254e3f09b291e22e1`. Bounded to these rules and synthetic requests.

### 计算目标名的配对断言（审查 #6363120424）

共享夹具包含普通匹配规则 `setvar:TX.%{TX.seed}=plum`：规则 1 先设定 `TX.seed=pear`，后续普通规则 5 匹配 `TX:pear` 并记录 `computed destination [plum]`。这单独测量目标名的运行时宏展开，而非 RHS 复制。两端使用相同物理配置，均加载五条规则；POST 的继承默认消息、SecAction、TX.copy 读取和计算目标 TX.pear 读取及顺序一致。新鲜 GET 仅有空值的 SecAction 消息。没有推断默认动作与显式动作内部顺序。配置 SHA-256、版本、命令及原始输出摘要见英文部分。本结论仅限上述物理规则及合成请求。
