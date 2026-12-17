# 标量 TX 的 `SecRuleUpdateTargetByMsg` 增量（T-2224）

## 公开来源与重构

公开来源为 PR #938 讨论项 **#7797428614**，已完整读取所有分页至 `next_offset: null`。报告称，在端点 `9a624f131735533602e60ee528c828c48e6fbc0a`，未修改的 v3.0.17 接受 `scalar-update-unsupported.conf`，Rust 则拒绝命中标量 TX 规则的 ByMsg 更新（`message target update matched a rule with unsupported target form`）。评论还提到一条成功的标量 `TX.fruit=Quince` multiMatch 规则。公开评论没有原始配置及完整输入；原始夹具不可用，本目录文件按公开披露的 TX/ByMsg/命名参数标签明确重构，不声称与不可见的原始源码一致。没有使用私有 artifact 或仓库 checkout 恢复夹具。

公开基线报告 native 加载成功、Rust 加载拒绝；提到七笔 native 事务但没有逐条投影结果。Rust 加载失败所以没有事务输出。该历史报告与任务基线 `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` 分开。Designer 对重构输入的 BEFORE/AFTER 配对观察待补充，并须绑定准确端点。

## 实现边界

普通标量 `TX:name` 规则匹配 ByMsg 更新时，可追加正向字面命名 `ARGS`、`ARGS_GET` 或 `ARGS_POST` 选择器。原 TX 仍是候选；新增参数作为独立候选，使用既有内建 String 操作符和转换。仅在此已测的 String 路径支持 `multiMatch`，各轮重放但不写回 TX。消息元数据和有序 logdata 与选中候选关联；一次命中只产生一条消息。

标量 TX 更新暂不支持 header、整集合/计数、排除项、模式选择器、非 String 操作符及取反条件，并返回结构化 `Unsupported`，不静默忽略。既有 request-variable 更新、ById/ByTag 参数行为和原参数行为由共享 `target_update` 测试二进制覆盖。

## 共享夹具与命令

`rules.conf` + `cases.tsv` 以及 `multimatch.conf` + `multimatch-cases.tsv` 是两端共同使用的物理文件。用例覆盖原目标、新增目标、两者、均不命中、重复命中和新增目标缺席；元数据含 message、tag、version、revision、有序 logdata。其他永久用例覆盖标签变化/缺失、不支持形式及计数控制。

```sh
cargo run --locked -p modsec --example scalar_target_measure -- verification/gaps/T2224-scalar-target-update
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/T2224-scalar-target-update/native_measure.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2224-native
/tmp/t2224-native verification/gaps/T2224-scalar-target-update
```

配对报告须保留端点 SHA、命令、源码/配置身份、版本、加载结果、有序 case/message 和原始输出。`versions.txt` 列出 Rust/Cargo、安装的 modsecurity/pkg-config、C++ 编译器及官方压缩包校验和；无环境转储或凭据。`rust-after-51e365b.txt` 是检查点 `51e365b67a81d45449d39f7fd17e12071d699416` 的 Rust-only 输出，不是 native 差异结果。`rust-after-e97dc2bd.txt` 为更早且已替代的 Rust-only 运行。

## 检查点 `51e365b67a81d45449d39f7fd17e12071d699416` 的 Rust 观察

两组规则均加载成功，阶段均为 Continue。普通用例 `original-only`、`added-only`、`both`、`multiple-added`、`absent-added` 各产生一条消息（31982）；`neither` 无消息。Added-only/both 的 logdata 为 `ARGS_GET:added=pear|ARGS_GET:added=pear`；original-only/无新增目标为 `TX:fruit=pear|TX:fruit=pear`。Tag/version/revision 为 `fruit-tag`/`fruit-v1`/`7`。multiMatch 的 original-only、added-only、both 各产生一条消息（31988），匹配值 `quince`，选中名为 `TX:fruit` 或 `ARGS_GET:added`；neither 无消息。原始字节向量输出保存在 `rust-after-51e365b.txt`。

这些有限的无害样例不证明通用操作符一致性、链、模式、排除、计数选择器、响应/header 目标、安全行为或普遍兼容。计数仅为无关保留控制。

## §6.4 影响清单

生产改动位于 `compile.rs`（在 `RuleCondition::TxValue` 保存新增目标）、`evaluate.rs`（用既有 String 操作符/转换求值命名 ARGS 候选）和 `lib.rs`（保存新增列表）。间接调用为既有安全函数 `RequestVariables::try_resolve` 的 ARGS 路径。此受限 String/ARGS 路径未新增或修改项目自有 unsafe 函数/块/impl、C ABI 或 native 对象，也不会触达这些对象。`detectSQLi`/`detectXSS`、FFI 和生产 libmodsecurity 不在支持范围。依赖与 Cargo.lock 未变。

## 检查

在 `51e365b67a81d45449d39f7fd17e12071d699416`：定向 `target_update` 44 项、`multi_match` 15 项、`modsec --lib` 281 项通过；`RUSTFLAGS='-D warnings'` 锁定 workspace 构建、`cargo test --workspace --locked`、全目标 workspace Clippy `-D warnings` 和 nightly workspace fmt 均通过。Native 客户端源代码针对安装的 pkg-config v3.0.17 编译成功；Designer 配对报告补充前不声称 native 测量已完成。
