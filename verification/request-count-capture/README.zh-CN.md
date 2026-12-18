# 请求计数捕获核对（T-2857）

## 范围与结果

指派主线：`76eb179f4bd72b3ab0df65c68835918d9baace9c`。
公开 #1373 评论 7834722188 声称普通 RequestCount 捕获缺失。
链接的工件 `72ea8880-2e85-4011-b784-13755dc2f435` **只有文字摘要**，
原文保存在 `original-report.txt`，没有原始夹具字节或原始观测。
因此不声称精确重放该未保存的原例。`inputs/reconstructed.conf` 明确是
根据所述 `inputs/00.conf` 替换操作重建的夹具（ARGS:mango、ID
991001–991009）。`inputs/reduced.conf` 是新建的精简假设夹具，
不是声称从无法取得的原始字节缩减所得。

精简夹具在未修改的主线上，普通计数 1/2 的捕获已一致：原版与 Rust
回调及保留日志的 logdata 均为 `1|1|1`、`2|2|2`；直接读回的
TX.0/TX.1、TX.snap 均为 1/2，后续 TX 规则均匹配。
矩阵包括零计数、缺失成员、动态模式、字面量/模式/全部参数选择器、
查询/表单来源、阶段 1/2、无 capture 和无效正则加载。
**18 个文件对 / 80 个事务 / 两个加载拒绝对，范围内差异为零**。
阶段 1 的表单计数正确地看不到请求体值，不能与阶段 2 表单计数混比。
每个规则集复用于多个独立的新事务。

这些证据不支持修改生产引擎。现有计数正则求值器已保存捕获范围及其
自有转换后主题，在元数据/动作之前发布捕获。公开报告的普通捕获缺失
**未复现**；既未证实引擎缺陷，也未确定原适配器的具体故障。
独立的 TxCount 问题（#1379）、目标更新（T-2853）及任意链/轮次调度
不在本次修复范围内。

## 重现与规范化

```
OUT=/tmp/t2857-paired bash verification/request-count-capture/reproduce.sh
python3 verification/request-count-capture/compare.py /tmp/t2857-paired
python3 verification/request-count-capture/compare.py --self-test
bash verification/request-count-capture/adapter-kat.sh
cargo test -p modsec --test request_count --locked --offline capture_readback
```

本地公开 API 客户端源于已提交的准入客户端，仅增加直接读取
TX.0/TX.1/TX.2。未修改参考实现源码，无插桩、外部流量或敏感环境收集。
`provenance.txt` 记录允许收集的构建元数据及参考归档身份；原版 stderr
保留运行时 v3.0.17 身份。原始 REASON 行保存匹配主题及正则偏移；
不要求 Rust 与其措辞/内部偏移相同。比较器检查加载接受/拒绝、阶段完成、
无干预、回调与保留消息顺序、阶段/规则关联、严重度/标签、直接 TX 值和
事务身份。原版在保留消息之间输出元数据，Rust 随后输出；仅规范化这种
元数据交错及阶段 API 表示。忽略原版独有的 REASON 文本，不忽略捕获或
元数据内容。已知答案控制拒绝捕获 logdata/读回缺失、logdata 改变、阶段
错误、事务关联改变和错误接受无效模式。不声称随机验证数量或完整兼容。

`before/` 保存使用未修改旧准入客户端的首轮精简观测（仅读回 TX.snap）；
`after/` 保存扩展矩阵。`exploratory/multi.*` 保留**独立的**计数
multiMatch 轮次缺失，不是普通捕获失败，见单独 Gap。

## 已证明的适配器修正

旧准入脚本假定 `$WORK/target/debug/combined-probe`，但 Cargo 可能采用
不同的继承 `CARGO_TARGET_DIR`，从而执行旧程序或在测试前失败。
本次局部适配器从 Cargo `compiler-artifact` JSON 取得真实可执行文件，
核对实际 modsec 依赖清单路径，记录程序哈希和源码版本，要求生产引擎
源码无修改。已知答案控制设置 `WORK=/tmp/t2857/redirected`、
`CARGO_TARGET_DIR=/tmp/t2857/probe/target`：旧假定路径不存在，JSON
选择的程序仍完成全部 80 例且零差异。这证明真实路径假设故障及修正，
**不能**证明它导致原文字报告（原报告使用 `cargo run`）。未悄然改写共享
适配器或历史结果。仅有叙述的历史证据仍无法复核。

## 工程与检查

永久测试在现有 `request_count` 二进制中作为模块，保留单例筛选。
实质断言覆盖回调/保留投影、直接捕获、下游 TX 效果、事务隔离、
无 capture 和无效正则控制。依赖、公开 API、生产及 unsafe 代码均未改变，
既有项目 unsafe/FFI 不变量不受影响；不声称新增 unsafe 验证结论。
仍需独立审查及验收；各项检查分别记在 `checks.md`。
