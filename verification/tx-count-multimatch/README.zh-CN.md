# 独立 TX 计数 multiMatch（T-2865）

## 设计与范围

当前仍为快速迭代阶段，尚未满足 §2.2。这是有限的加载与执行扩展，
不是完整的 multiMatch 支持。#1379 的五个公开未解决输入仍保存在
`verification/tx-count-capture/inputs/`，其历史 before/after 输出也未删除。
永久 Gap 为 `verification/gaps/T2838-TX-COUNT-CAPTURE-001.md`，
独立复验前保持开放。

根因：编译器明确拒绝所有 TX 计数 multiMatch，原求值分支仅对最终转换
结果求值一次，没有成功轮次上下文。本次仅允许独立、正向、非阻断的
TX 计数规则使用原有数字、字符串、非全局正则操作符（不含 GeoLookup）。
链首、链成员、否定和 deny/redirect 的 multiMatch 仍明确拒绝。
其他选择器的加载限制不变。

副作用执行前固定十进制计数，使用原有转换路径取得原值和转换结果，
仅合并相邻相同结果。每个成功轮次拥有自己的匹配上下文和捕获范围。
复用现有独立轮次调度器，逐轮发布捕获、TX setvar、展开后的元数据、
回调及保留消息。可选分组在提交时发布，避免后轮分组泄漏到前轮消息。
没有 multiMatch 时原有提前捕获发布行为（包括否定和失败链）不变。

未修改 RequestCount 求值器、附加目标行为、依赖、FFI 契约或 unsafe
实现。与 T-2863 设计协调确认分支互不重叠，测试模块独立。原有安全
正则 API 现在用于更多输入，间接 PCRE2 路径仍须由已指派的独立 Safety
人员评估影响；不主张豁免，也不自行批准。

## 证据与复现

实现检查点：`8305996b3f40d5f8d7409e8f0c564b53db78c0de`、
`a6279c4fc9ad62fe77e56f964c578084b6c7f4c3`。
初始检出：`9385a10be2f8fd8e0063cb26f201f387f6025399`。

```sh
bash verification/tx-count-multimatch/reproduce.sh
cargo test -p modsec --test request_count --locked --offline tx_multimatch::
cargo test -p modsec --lib --test request_count --test phase1 --locked --offline
cargo clippy -p modsec --lib --test request_count --test phase1 --locked --offline -- -D warnings
cargo +nightly fmt --all -- --check
```

复用已有任务的公开 API 客户端，仅使用本地隔离普通合成夹具及附录 A
未修改的 ModSecurity v3.0.17，无外部测试流量、插桩、钩子、秘密或攻击
输入。归档和依赖来源见 `verification/tx-count-capture/provenance.txt`，
本轮环境见 `provenance.txt`。`after/` 保存原五个夹具和两个新增边界
夹具的输出，未删除历史失败证据。

作者对照：原 24 对文件（66 个事务及两对拒绝）全部一致，包含先前拒绝的
五个输入。新增可选分组、无变化转换：两对文件、六个事务一致。原比较器
保留历史范围，仍打印 `OUTSTANDING ... equal`；加
`--include-outstanding` 会使任何残留差异失败。比较器逐事务比较有序回调、
保留消息、元数据及 TX 回读，检查阶段返回、归属和未知字段；保留但不比较
原生诊断措辞及引用行，详见原 README。

永久分组测试回放五个原夹具及两个边界夹具，覆盖缺失、存在但为空、存在
成员，独立事务、不匹配、关闭 multiMatch、无变化转换、捕获、第二阶段
回读及明确错误边界。测试发现重复无变化轮次多计数，已以相邻去重修复。
开发中测试类型错误和临时错误位置的去重编辑均已修复并重跑，不在交付
源码内。

局限：不主张完整兼容、随机验证或独立结论。未认证轮次之间依赖状态的
操作符参数/副作用、自定义转换或动作副作用、阻断/链/否定 multiMatch、
计时、并发、审计/存储及全部干预 API。原单轮动态参数仍由已有捕获回归
保护。

## 检查账本（源码版本 614aed2）

所有检查保留继承的 Cargo 设置，锁定依赖并离线执行。后续仅修改文档和
保存证据，复用源码等价的结果，不重复未受影响的检查。

| 检查 | 命令/配置 | 结果 |
| --- | --- | --- |
| 干净受影响构建 | `cargo build -p modsec --locked --offline`，私有 `clean=true` 容器，无预热/sccache | 通过（23.44 秒）；仅复制依赖 registry，未复制构建产物 |
| 正常/边界/错误 | `cargo test -p modsec --test request_count --locked --offline tx_multimatch::` | 通过，5 个测试 |
| 受影响回归 / §2.1 / KAT | `cargo test -p modsec --lib --test request_count --test phase1 --locked --offline` | 通过，336 个库测试 + 200 个计数测试 + 131 个 phase1 测试，含转换已知答案测试 |
| Clippy | `cargo clippy -p modsec --lib --test request_count --test phase1 --locked --offline -- -D warnings` | 通过 |
| 格式 | `cargo +nightly fmt --all -- --check` | 通过 |
| 公开 API 配对夹具 | `bash verification/tx-count-multimatch/reproduce.sh` | 通过，原 24 对 + 新增两对 |
| 比较器回归 | `python3 -m unittest discover -s verification/tx-count-capture -p test_compare.py` | 通过，5 个测试 |

构建日志归档：`cafd2639-09f1-4149-8798-8fdba6dd37ad`；
回归：`adb1c36b-744f-42e3-b8a0-3d189d0e910d`；
Clippy：`a601d5d3-13ed-4bd9-9c74-1901bd39f04b`。
整个 workspace 的集成测试留给集成版本；本 PR 不主张完成全部官方/CRS
测试或达到最终覆盖率门槛。

范围内覆盖率：同一源码执行 `cargo llvm-cov -p modsec --lib --test request_count
--test phase1 --locked --offline --summary-only` 通过，工具版本 0.9.2。
本次受影响测试选择的行覆盖率为 **74.53%**（23,621 / 31,694 行），未新增
排除项。这不是整个 workspace 的覆盖率；未选择的正文、响应、扩展及其他
集成路径存在未覆盖代码，也不主张已测量新增加载/调度的每个分支。

最终源码版本：`614aed292ac94acc2b6d2f2608a433f8bc2313bb`。
最终差异核查删除了 TxCount 之外意外增加的捕获规划条件，将无关路径
逐字节恢复。修正后重跑全部账本检查及配对回放；以上最终源码账本取代
先前 a6279c4 结果。覆盖率归档：
`d4894969-9fa9-4bee-936b-fdfd20c379ce`（范围内行覆盖率不变）。

## 增量审查复现（ad9dafa2）

#1389 对 `a44b8bc818cbd87096906df3705f0603c70de84c` 的审查提出跨轮捕获
泄漏疑虑。作者复现**未确认**该问题。TxCount 已逐成功上下文向
`leaf_query_captures` 保存 `(captures, capture_subject)`，通用路径转入
`query_round_captures`；`execute_count_rounds` 在元数据和动作前选择对应
下标。被引用的 `planning_state` 发布属于带目标更新的 RequestVariables，
独立 TxCount 不经过该处。本次未改生产代码，原非 multiMatch 规划逐字不变。

新增永久反例探针 `inputs/distinct-rounds.conf` 使用 `^(0|3)(0)?$` 和
`t:hexEncode,t:hexDecode`，输入 `0 → 30 → 0` 使 TX.1 为 `0 → 3 → 0`。
TX.2 初值 `seedtwo`，仅第二轮填充，第三轮未参与时保留 `0`。两端保留记录均为：

```text
0|TX:Bloom|0|0|seedtwo|1
30|TX:Bloom|30|3|0|2
0|TX:Bloom|0|0|0|3
```

分组回归断言三轮保留消息、累积动作回读、最终 TX.2、第二阶段回读和三个
独立事务；保存的原生回放另覆盖 `/`、`/garden?petal=Rose`、`/`。
沿用公开原生客户端，调用本地未修改的 ModSecurity 3.0.17（pkg-config），
g++ 14.2.0；原始归档 SHA-256 仍为
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
Rust 为 1.100.1。输出保存于 `after/distinct-rounds.*`。
`reproduce.sh` 现强制比较原有 24 对和新增 3 对文件，全部一致。
未使用外部流量或插桩。这是作者证据，不替代独立审查、不关闭 Gap，
也不证明状态相关操作数或自定义副作用的行为。

增量检查基于 `ad9dafa2ff221a0dbc6631b209a70283f4c623eb`（继承设置，
锁定/离线）：`cargo test -p modsec --test request_count --locked --offline
tx_multimatch::` 通过 6 项；`cargo test -p modsec --lib --test request_count
--test phase1 --locked --offline` 通过 336 + 201 + 131 项；
`cargo clippy -p modsec --lib --test request_count --test phase1 --locked
--offline -- -D warnings` 通过；`cargo +nightly fmt --all -- --check` 通过。
公开成对回放通过（24 + 3 对）。复用上文干净环境生产构建和范围覆盖率：
生产代码和依赖未变；新增测试已编译、运行和 lint，未重新统计覆盖率。
产物：回归 `a20aa795-a2e5-4d1e-b131-aed0bf2ddff1`，Clippy
`8f19057f-267b-4031-8655-e75abcc077bb`，回放
`5ce3ebf5-da3d-44c8-b09c-c5461d972edd`。后续仅改文档。
