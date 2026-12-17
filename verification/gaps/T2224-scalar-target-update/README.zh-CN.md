# 标量 TX 的 `SecRuleUpdateTargetByMsg` 增量（T-2224）

## 公开反例与重构

来源为 PR #938 完整讨论项 #7797428614，已读取至 `next_offset: null`。报告称 v3.0.17 在 `9a624f131735533602e60ee528c828c48e6fbc0a` 接受 `scalar-update-unsupported.conf`，Rust 则拒绝命中标量 TX 的 ByMsg 更新。评论还披露 `TX.fruit=Quince`、ByMsg、命名 `ARGS_GET:addon` 及成功的 scalar multiMatch 规则，但没有原始配置或完整输入；原夹具不可用。本目录文件明确按公开标签重构，不声称与未公开源码一致；没有用私有 artifact 或仓库 checkout 恢复原始文件。

公开基线报告 native 加载接受、Rust 加载拒绝；提到七笔 native 事务但未逐条展示。Designer 在任务基线 `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` 上另测了公开标签重构，source/raw 证据保存在 `designer-e77/`，artifact `b287726d-39ef-4fea-b51e-e937ca0dc581`（SHA256 `e19a886e6bf92bd955d06aa6262380f012f6046db9acb8e16c6b131d572e49c4`）。这是参与设计者证据，不是独立审查。

## 支持边界与已测排除

普通标量 `TX:name` 规则可用 ByMsg 追加正向字面命名 `ARGS`、`ARGS_GET`、`ARGS_POST`。原始标量仍为候选；新增目标使用既有内建 String 操作符/转换独立求值。测试覆盖 original-only、added-only、both、neither、多命中、标签缺失/变化、元数据、计数控制和 TX/logdata 回读。既有 request-variable 更新、ById/ByTag 参数行为和 argument-original 行为仍由共享测试覆盖。

已测但排除 `multiMatch`。Designer 在较早准确 AFTER `ee77aeabe07b6b1c9d720db7f6c83c806e323f0f` 观察到 native 按原目标后新增目标输出消息（both 为 2 条，多命中为 3 条），Rust 仅输出一条新增目标消息。完整原始证据见 `designer-e77/REPORT-AFTER.md` 与 `designer-e77/raw-*`。当前 Rust 加载器对 scalar-TX 更新的 multiMatch 明确返回 `Unsupported`；native 接受该形式仍是加载差异，不声称兼容。Header、整集合/计数新增目标、排除、模式、非 String 操作符、取反条件也明确报错，不静默忽略。

## 检查点 5c 的准确配对重构

Designer 报告 `designer-paired-5c361c2/REPORT.md`（artifact `ad4a19e0-497c-4d82-a3e4-a81d711ce069`，SHA256 `6a04587b04c65775d06952c8e2bf096e70f23e70970593c9605804526f27970b`）在 BEFORE `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` 与 AFTER `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6` 使用相同无空格标签物理夹具。Native v3.0.17 接受两组规则；BEFORE Rust 两组均拒绝；AFTER Rust 接受普通规则并明确拒绝 multiMatch。普通用例中 7 项有 6 项投影一致。`both` 两端均发出一条消息，但 logdata 不同：native `ARGS_GET:added=pear|TX:fruit=pear`，Rust `ARGS_GET:added=pear|ARGS_GET:added=pear`。raw 与规范化记录保存在 `designer-paired-5c361c2/`；这是宿主可见差异。

我已修复该路径：保留匹配的原标量作为复数元数据，同时将 added 候选作为 singular `MATCHED_VAR`。`scalar_tx_added_candidate_metadata_round_trips_in_ordered_messages` 断言 native 实测有序 logdata 字节。当前共享夹具另加 TX 回读规则 31990，此规则是在 5c 配对测量之后加入，因此尚不声称 native TX 回读结果。修复检查点须重新精确配对测量。

## 夹具与复现

`rules.conf`/`cases.tsv` 和 `multimatch.conf`/`multimatch-cases.tsv` 为共享物理文件。普通夹具包括 `quince-ledger`、`orchard-target`、`orchard-v1`、revision 7、计数控制和 TX 元数据回读。Rust 源客户端输出有序消息；C++ 源使用安装的未修改 v3.0.17 公共 API。

```sh
cargo run --locked -p modsec --example scalar_target_measure -- verification/gaps/T2224-scalar-target-update
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/T2224-scalar-target-update/native_measure.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2224-native
/tmp/t2224-native verification/gaps/T2224-scalar-target-update
```

`rust-after-8378c884.txt` 为复数元数据修复前检查点 `8378c884edd28e71f58bdd5e943d46a8fd430757` 的 Rust 原始输出，不是 native 差异结果。`versions.txt` 记录 Rust/Cargo、pkg-config v3.0.17、C++ 编译器及官方源码压缩包校验和；不含环境转储或凭据。

## §6.4 影响

生产改动位于 `compile.rs`（为 `RuleCondition::TxValue` 保存受支持新增项）、`evaluate.rs`（解析命名 ARGS 并区分原始/新增匹配上下文）及 `lib.rs`（保存新增目标）。新路径调用安全 Rust `RequestVariables::try_resolve`；目标更新复数元数据直接使用原标量上下文或 added 回退，不进入 collection-index FFI。未新增/修改项目自有 unsafe 函数/块/impl、C ABI、native 对象、依赖或 lockfile。既有无关 collection-index/detector FFI 不会由此受限 String/ARGS 路径触达。生产代码未链接 libmodsecurity。

## 检查

在 `8378c884edd28e71f58bdd5e943d46a8fd430757`（复数修正前）：target_update 45、multi_match 15、modsec lib 281 及 workspace tests 通过；全目标 Clippy `RUSTFLAGS='-D warnings'` 和 nightly fmt 通过。带 `-D warnings` 的锁定 workspace build 在 `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6` 通过，8378 时生产 Rust 源未变。复数修正之后，聚焦回归和 `target_update` 45 项本地通过；须在新检查点重跑 workspace build/tests、Clippy/fmt 和 exact-head native 配对。
