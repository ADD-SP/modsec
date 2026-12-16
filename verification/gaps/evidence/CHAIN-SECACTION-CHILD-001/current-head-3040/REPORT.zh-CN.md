# 当前 head 配对输入补充运行

## 版本与来源

这是 PR #894 精确任务 head
`3040d42d346bd833b768168a1fb4fe3641a0e527` 的作者侧补充证据，不是独立复验。
它补上先前报告中 Designer 配对 Rust 运行停在
`e34825987b74c599a27428b4293080ec73f6bb14` 的具体限制。新增提交仅恢复
`SecComponentSignature` 处的链重置并增加其强类型错误回归；本次在新 head 上
检查完整既有夹具矩阵。

相同物理原生夹具、`inputs.tsv`、C++ 客户端、原生 v3.0.17 原始观测及 Rust
修复前结果来自 Designer 源码证据包（SHA-256
`178c198a7099ed41921832f112a0e2c88d0c7b4c868dad10dee2f739ee9275ad`）。父目录
保留原生报告与来源信息。证据包较早的配对报告比较原生与 Rust 基线/修复版，
并明确记录 Rust 独立 SecAction 消息来源行差异。本次复用未变的原生及基线
观测；没有重新构建或运行原生。未声称这是独立原生确认。

全部 13 个相同物理配置均在当前 Rust 版本运行 `file` 和 `text` 模式。每次调用
加载一次规则集，并处理相同顺序的七个全新事务。`raw/` 原样保留宿主返回/阶段、
事务快照、根 ID/成员范围/顺序、有序消息及 TX 存在性/值读回。共 26 次调用、154
个完成事务。输入仅是普通合成水果查询标签与 pass/log 效果。配置包含 #885 原始
公开控制、明确标记的重建版动作后子规则、命名的一/二/三链接控制、尾链与完成链、
显式 ID/phase 控制、普通默认 phase，以及强类型错误孤立子规则和 disruptive 子规则。
不含独立的双成员悬空 EOF 案例。

## 复现

在所述 SHA 的作者主 checkout 上，用 `git archive` 创建干净源码快照，并将 Designer
证据包中已检查的公开 Rust API 临时消费端复制到快照的 example 目录。运行时未改
产品源码。精确构建命令：

```sh
CARGO_TARGET_DIR=/tmp/t1751-target-head-3040 \
RUSTFLAGS='-D warnings' cargo build --offline --locked \
  --manifest-path /tmp/t1751-head-3040/Cargo.toml \
  -p modsec --example t1751_pair
```

构建通过。之后使用该可执行文件和相同物理 `inputs.tsv`，对每个配置执行两种模式；
命令形式：

```sh
/tmp/t1751-target-head-3040/debug/examples/t1751_pair \
  file|text <physical-config.conf> <physical-inputs.tsv>
```

实际 stdout/stderr 保存在 `raw/`。同输入原生结果比较命令：

```sh
python3 /tmp/t1751-pair/rust/compare.py
```

已检查的比较器源文件位于参与者归档。它解析公开读回并断言加载接受性、组根/身份/
范围/顺序、宿主/阶段结果、事务序列、有序消息（仅将另行报告的来源行字段分开）、
TX 存在性/值、file/text 一致性及重复命中/新事务隔离。机器可读结果为
`comparison.json`，实际摘要 stdout 为 `comparison.stdout`。原生源码行与 Rust 消息
来源行差异仍保留，并未静默归一化。具体而言，Rust 独立 SecAction 消息仍为
`origin=None`/行 0，而原生提供声明行。因此这仅证明本范围内的链关联与执行行为一致，
不代表全部可观察上下文一致。

## 结果与范围限制

比较器报告当前 Rust 的 13 个配置均通过：每个原生接受配置均被接受，并保持测得的
组身份/范围/顺序及有序消息/TX 行为；两个无效控制仍拒绝；154 个事务均完成。父报告
另保留历史 Rust 基线/修复比较。三链接命名用例中，完整链先于中间独立动作执行，动作
仍保留身份与相对顺序。命中、前缀未命中、starter 未命中及新事务保持测得的 TX 存在性/
值差异。SecAction 来源行差异是比较中唯一单独处理的可观察字段。

消费端仅使用公开 API，不检查编译器内部。本次不是重新运行原生、独立审查、§6.4
Safety 评估、官方/CRS 测试、大规模随机测试、完整错误放置矩阵，也未覆盖 include、
增量加载、回调、审计/干预、并发或其他阶段。未涉及 FFI、`unsafe`、依赖、网络、
真实流量或敏感输入。
