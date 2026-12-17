# 标量 TX 的 `SecRuleUpdateTargetByMsg` 增量（T-2224）

## 公开反例与重构

引用来源为 PR #938 讨论项 **#7797428614**，已完整读取至 `next_offset: null`。该项报告 v3.0.17 在端点 `9a624f131735533602e60ee528c828c48e6fbc0a` 接受 `scalar-update-unsupported.conf`，Rust 则拒绝作用于标量 TX 目标的 ByMsg 更新。公开信息还披露了 `TX.fruit=Quince`、ByMsg、命名 `ARGS_GET:addon` 标签及成功的 scalar multiMatch 规则。公开正文没有原配置或完整输入；原始夹具不可用，`rules.conf`/`cases.tsv` 是明确重构，不声称复原不可见的原始内容。未使用私有 artifact 或仓库 checkout 恢复原夹具。

该公开基线报告 native 加载接受、Rust 加载拒绝；提及七笔 native 事务但没有逐条输出。Designer 针对另一组公开标签重构，在任务基线 `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` 与 v3.0.17 独立测量（source-only 证据见下）：native 接受 13/13 配置，Rust 接受 6/13，48 笔共同执行的消息投影一致。此为 Designer 证据，并非独立审查；输入是 `designer-e77/` 中列出的物理文件，与本目录更新后的共享文件不同。

## 实现边界与明确排除

普通标量 `TX:name` 规则的 ByMsg 更新可追加正向字面命名 `ARGS`、`ARGS_GET`、`ARGS_POST`。原 TX 仍为候选；新增值使用现有内建 String 操作符/转换独立求值。覆盖 original-only、added-only、both、neither、多物理命中、标签缺失/变化、元数据及有序 logdata。既有 request-variable 更新、ById/ByTag 参数行为和 argument-original 行为仍由共享测试二进制覆盖。

已测量但**排除** `multiMatch`：Designer 的 `ee77aeabe07b6b1c9d720db7f6c83c806e323f0f` 证据显示 native 在 both 时按原目标后新增目标输出 2 条消息，多命中时输出 3 条；Rust 两种情形均仅输出新增目标的 1 条消息。完整证据及范围限制见 `designer-e77/REPORT-AFTER.md`、`raw-native/`、`raw-after/`，artifact `b287726d-39ef-4fea-b51e-e937ca0dc581`，SHA-256 `e19a886e6bf92bd955d06aa6262380f012f6046db9acb8e16c6b131d572e49c4`。当前编译器明确拒绝 scalar-TX 更新的 multiMatch，不再接受错误的消息数。Native 接受该变体仍是已知加载差异，不声称兼容。

Scalar TX 更新同样明确不支持 header、作为新增目标的整集合/计数、排除项、模式选择器、非 String 操作符和取反条件，均返回结构化 `Unsupported`。不静默丢弃语法。计数规则仅作为无关控制。

## 共享输入与命令

`rules.conf` + `cases.tsv` 及 `multimatch.conf` + `multimatch-cases.tsv` 是两端公共客户端读取的物理文件；原始观察须保留端点和文件校验值。使用公开披露的无空格标签 `quince-ledger`、`orchard-target`、`orchard-v1`、revision `7`。Rust 客户端记录加载结果和有序消息；C++ 源码使用本机安装的未修改 v3.0.17 公共 API。

```sh
cargo run --locked -p modsec --example scalar_target_measure -- verification/gaps/T2224-scalar-target-update
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/T2224-scalar-target-update/native_measure.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2224-native
/tmp/t2224-native verification/gaps/T2224-scalar-target-update
```

`versions.txt` 记录 Rust/Cargo、pkg-config v3.0.17、C++ 编译器和官方源码压缩包校验和。`rust-after-5c361c2.txt` 是检查点 `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6` 的 Rust-only 原始输出。此前因标签含空格而 native 拒绝的尝试不作配对结论；Designer 对当前物理文件在基线及此检查点的配对请求已发出，尚不声称完成。

## 检查点 `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6` 的 Rust 结果

`rules.conf` 加载成功；`original-only`、`added-only`、`both`、`multiple-added`、`absent-added` 各产生一条消息（31982），`neither` 无消息。Added-only/both 的 logdata 为 `ARGS_GET:added=pear|ARGS_GET:added=pear`；original-only/无新增目标为 `TX:fruit=pear|TX:fruit=pear`。Tag/version/revision 为 `orchard-target`/`orchard-v1`/`7`。两个新增参数的 `count-control` 仅产生无关规则 31989，数据为 `ARGS_GET:added=2`；标量更新规则未命中。`multimatch.conf` 明确返回 `Unsupported`，错误为 `multiMatch with scalar TX target updates is unsupported`；不声称该规则集有 Rust 事务结果。完整字节向量输出见 `rust-after-5c361c2.txt`。

这些有限的无害夹具不证明通用操作符一致性、链、模式、排除、计数选择器、header/response 目标、安全行为或普遍兼容。

## §6.4 影响清单

生产改动：`compile.rs` 为 `RuleCondition::TxValue` 记录受支持的新增目标；`evaluate.rs` 解析命名 ARGS 候选并使用既有 String 操作符/转换；`lib.rs` 保存更新列表。间接运行时调用为安全函数 `RequestVariables::try_resolve` 的 ARGS 路径。此受限 String/ARGS 路径未新增、修改或触达项目自有 unsafe 函数/块/impl、C ABI 或 native 对象。Detector FFI 和生产 libmodsecurity 不属于范围。依赖与 Cargo.lock 无变化。

## 检查

在准确检查点 `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6`：定向 `target_update` 44 项、`multi_match` 15 项、`modsec --lib` 281 项通过；带 `RUSTFLAGS='-D warnings'` 的锁定 workspace 构建、`cargo test --workspace --locked`、全目标 Clippy `-D warnings` 和 nightly workspace fmt 均通过。Native 客户端源代码已针对 pkg-config v3.0.17 编译；当前物理夹具的 native 配对结果待补充。
