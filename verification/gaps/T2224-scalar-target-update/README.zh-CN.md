# 标量 TX 的 `SecRuleUpdateTargetByMsg` 增量（T-2224）

## 公开反例与重构

来源为 PR #938 完整讨论项 #7797428614，已读取至 `next_offset: null`。报告称 v3.0.17 在 `9a624f131735533602e60ee528c828c48e6fbc0a` 接受 `scalar-update-unsupported.conf`，Rust 则拒绝命中标量 TX 的 ByMsg 更新。评论还披露 `TX.fruit=Quince`、ByMsg、命名 `ARGS_GET:addon` 及成功的 scalar multiMatch 规则，但没有原始配置或完整输入；原夹具不可用。本目录文件明确按公开标签重构，不声称与未公开源码一致；没有用私有 artifact 或仓库 checkout 恢复原始文件。

公开基线报告 native 加载接受、Rust 加载拒绝；提到七笔 native 事务但未逐条展示。Designer 在任务基线 `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` 上另测了公开标签重构，source/raw 证据保存在 `designer-e77/`，artifact `b287726d-39ef-4fea-b51e-e937ca0dc581`（SHA256 `e19a886e6bf92bd955d06aa6262380f012f6046db9acb8e16c6b131d572e49c4`）。这是参与设计者证据，不是独立审查。

## 支持边界与已测排除

普通标量 `TX:name` 规则可用 ByMsg 追加正向字面命名 `ARGS`、`ARGS_GET`、`ARGS_POST`。原始标量仍为候选；新增目标使用既有内建 String 操作符/转换独立求值。测试覆盖 original-only、added-only、both、neither、多命中、标签缺失/变化、元数据、计数控制和 TX/logdata 回读。既有 request-variable 更新、ById/ByTag 参数行为和 argument-original 行为仍由共享测试覆盖。

已测但排除 `multiMatch`。Designer 在较早准确 AFTER `ee77aeabe07b6b1c9d720db7f6c83c806e323f0f` 观察到 native 按原目标后新增目标输出消息（both 为 2 条，多命中为 3 条），Rust 仅输出一条新增目标消息。完整原始证据见 `designer-e77/REPORT-AFTER.md` 与 `designer-e77/raw-*`。当前 Rust 加载器对 scalar-TX 更新的 multiMatch 明确返回 `Unsupported`；native 接受该形式仍是加载差异，不声称兼容。Header、整集合/计数新增目标、排除、模式、非 String 操作符、取反条件也明确报错，不静默忽略。

## 检查点 5c 的准确配对重构

Designer 报告 `designer-paired-5c361c2/REPORT.md`（artifact `ad4a19e0-497c-4d82-a3e4-a81d711ce069`，SHA256 `6a04587b04c65775d06952c8e2bf096e70f23e70970593c9605804526f27970b`）在 BEFORE `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` 与 AFTER `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6` 使用相同无空格标签物理夹具。Native v3.0.17 接受两组规则；BEFORE Rust 两组均拒绝；AFTER Rust 接受普通规则并明确拒绝 multiMatch。普通用例中 7 项有 6 项投影一致。`both` 两端均发出一条消息，但 logdata 不同：native `ARGS_GET:added=pear|TX:fruit=pear`，Rust `ARGS_GET:added=pear|ARGS_GET:added=pear`。raw 与规范化记录保存在 `designer-paired-5c361c2/`；这是宿主可见差异。

我已修复该路径：保留匹配的原标量作为复数元数据，同时将 added 候选作为 singular `MATCHED_VAR`。`scalar_tx_added_candidate_metadata_round_trips_in_ordered_messages` 断言 native 实测有序 logdata 字节。当前夹具含 TX 回读规则 31990。

参与设计者随后在准确任务基线 `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` 和修正检查点 `10b9f1a7fc8820a646dab89879c9b51a74e55138` 上，使用相同物理 `rules.conf`/`cases.tsv` 配对，并运行安装的未修改 native v3.0.17。Native 接受；基线 Rust 报 Unsupported；修正后的 Rust 接受。七项普通有序消息/计数/元数据/logdata 投影均一致，覆盖 original-only、added-only、both、neither、缺失 added 的重复输入、多命中、标签变化和无关计数控制。Both-hit logdata 为 `ARGS_GET:added=pear|TX:fruit=pear`；后续 TX 回读两端均观察到 `ARGS_GET:added/pear`。Native phase 返回 1 与 Rust Continue 是不同 API 表示，不声称文本相同。这是参与实现团队的证据，不是独立验证；未重新测量未变化的 multiMatch 差异。

Source-only 配对材料由参与者提交为 artifact `7653c28a-8a42-4339-84dd-1a970e4dc510`（SHA256 `17ebb8d6f6a83ecc491ccae38bb328bda2c83b4e9c629f2da04d3b475043884e`），包含共享输入、客户端、版本、原始结果、规范化断言和复现报告。当前 workspace 的 artifact 下载工具无法访问该 artifact，故尚未将这些新材料纳入仓库。参与者称此前 artifact 不可用后从准确检查点获取文件；不主张物理 inode 连续性。本地 `rust-after-10b9f1a.txt` 是该准确检查点的 Rust 有序原始输出。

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

在 `10b9f1a7fc8820a646dab89879c9b51a74e55138`：锁定 workspace build（`RUSTFLAGS='-D warnings'`）、target_update（45）、multi_match（15）、modsec lib（281）、锁定 workspace tests、全目标 workspace Clippy（`-D warnings`）及 nightly fmt 检查通过。上方 native 配对由参与设计者完成，并非独立验证。

## 集成观测 #7801011894 后续回归

较新的公开评论位于 PR #1086 的讨论项 #7801011894。已读取完整五项讨论（`next_offset: null`），并依据完整评论正文复现其中原样 fenced 的 `minimal.conf`；文件 SHA-256 为 `dbd53e62e4bcaa7233bb9b87cdc433f28e5a3deae7783a32ffad31b9e9ab1177`。公开输入为 POST `/basket?vine=guava`，表单 `crate=lychee`，保存在 `minimal-input.txt`（SHA-256 `4026e9bcc5b3e9d27e90d5e00d4e8f00188a4de55a9b64f043e0f9af734b9785`）。哈希用于核对已保存字节与公开 fenced 配置；公开评论未提供哈希或历史夹具字节，因此不声称与历史文件字节完全相同。评论记载有序规则 ID `[426611, 426612]`，且 426612 的 logdata 为 Rust `1`、原生 v3.0.17 `2`。

永久回归 `scalar_tx_message_addition_replays_ordinary_tx_effects_per_match` 位于共享 `target_update` 测试二进制，直接加载上述物理规则文件，并通过 Rust 公开 API 提交相同 URI/query 和表单字段。测试断言有序的单条目标规则消息、后续 TX 读回、新事务隔离，以及独立良性响应体见证中的 phase 4 TX 读回。Phase 4 见证不是公开最小规则文件的一部分。实现不新增语法、不使用 `multiMatch`。原生 BEFORE/AFTER 配对测量由参与实现的 Designer `agent-5378` 执行；以其提供的精确检查点报告/观测为准，此处不声称独立证据。

完整的仅源码 BEFORE/AFTER 配对材料保存在 `paired-author-evidence/`（Designer artifact `4b3a473c-8848-4ebe-8545-156101f84db0`，SHA-256 `5f342dd01c41789af5af43759c05b689304fdd437d2d79c920fb6081ee47b764`）。其中包括从源码编译的公开 API 客户端、双方共用的物理夹具/输入、原始有序输出、规范化投影、断言结果、命令、允许记录的版本和端点来源。精确任务分叉 `3d5f6235fc27a3581554381b17b7be4092e966eb` 的 112 项中 93 项一致、19 项不同；生产检查点 `e98d410e0a13078040bb23dd505b52bfee15a793` 的 112 项全部一致、0 项不同，观测断言 43/43 通过。这些是参与实现者测量，非独立验证。运行环境重启导致旧临时文件丢失；从精确归档字节恢复并核验哈希，最终两个客户端使用同一组恢复后的物理输入，重新编译原生程序的输出与此前原始输出逐字一致。不声称跨轮 inode 连续性。公开输入未指定的宿主细节及缺失的历史夹具字节，已在 `paired-author-evidence/README.md` 和 `AFTER.md` 说明。

本次实现仅修改 `crates/modsec/src/evaluate.rs`：保留标量 TX 目标成功候选上下文，交由已有普通 TX 动作调度器按每个成功候选重放普通 TX setvar 动作段。候选上下文保留一条规则消息以及原有单复数投影。新增代码为安全 Rust，不直接调用项目自有 unsafe 或 FFI；路径使用既有安全请求参数解析器及事务状态。未发现此次修改的 unsafe 对象或依赖，也没有新增间接 unsafe 边界。本次不对仓库中无关 unsafe 代码作 §6.4 安全结论。

范围仅限标量 TX 普通 String 匹配及成功的命名 ARGS 效果；不扩展到 regex/capture、multiMatch 或其他不支持形式。仅使用隔离的水果标签 pass/log 示例。
