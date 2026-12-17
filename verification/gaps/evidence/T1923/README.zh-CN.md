# T-1923 配对证据（参与设计者测量）

此证据用于记录 `RESPONSE-HEADER-REGEX-LOGDATA-001` 的局部修复和关联差异。它不是独立验证、独立审查、安全放行、广泛兼容性结论或 Gap 关闭。原始压缩包 `paired.tar.gz` 包含基线与候选源文件、同一物理输入夹具、原始客户端输出、比较结果、脚本和来源/命令矩阵。SHA-256：`07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`。

## 修订版本和方法

- 基线：`e2ffdc5000108ad951f5d5de7d3b9c5760877522`。
- 候选：`4796d030d07de335d6ab880f95bb4c0a9969786c`。
- 原生参照：已安装且未经修改的 ModSecurity 3.0.17；`pkg-config --modversion modsecurity` 为 `3.0.17`，使用的 `processURI(uri, method, version)` 签名正确。官方归档 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
- 两个 standalone 公共 API 客户端逐一读取相同的物理 `labels.conf`、`counts.conf`、`counts-values.conf`、`cases.tsv` 和 `keys.txt`。每个配置 22 个事务，每个事务记录 phase 1/2/3，共 66 个快照；每端合计 198 个快照。保留全部输入、调用、相位结果、消息 ID/text/logdata/有序 tags、TX 值及原始 stdout/stderr。未将原生 phase 返回值 `1` 等同于 Rust `Continue`；无干预判断。
- 原始完整 35 规则/9 规则配置、12 行和 36 个快照均不可用。规则 893209 逐字保留；其余输入是根据公开报告重构或新增，不能宣称精确重放原始所有反例。

## 独立复现命令和结果

解压到私有目录后，在含两个提交的仓库中运行：

```sh
REPOSITORY=/workspace bash baseline/reproduce.sh
REPOSITORY=/workspace bash changed/reproduce.sh
```

脚本使用 `c++ -std=c++17` 和 `pkg-config --cflags --libs modsecurity` 构建原生客户端，使用 `cargo build --locked -p modsec --example probe1923` 构建 Rust 客户端；随后两端均执行三种配置。作者在主检出独立运行两条脚本，均退出 0；六份原生/Rust stdout 与压缩包保存版本逐字节一致。原始 stderr 含运行时 ID/时间信息，未要求字节相同。

候选相对基线：

- 标签完整观测一致从 46/66 提高到 61/66；之前仅 logdata 不同的 15 个快照均与原生一致。公共规则 893209 的 kumquat→nectarine 输入现在原生/候选均为 `RESPONSE_HEADERS:X-Basket=nectarine`；反转输入均为 kumquat；literal 控制、X-Note 对照、TX 及 ID/message/tag 序列保持不变。
- 仍有五个完整快照因单独的大小写变体谓词差异而不同（见 `RESPONSE-HEADER-PATTERN-CASE-ASSOCIATION-001`）。它不是剩余 logdata 关联差异。
- 数值 named-count 对照仍为基线/候选一致：26/66 快照完整相同、40/66 不同；原生附加后的匹配名称数量为 1 或 2，Rust 为 0。另一个构造 count 对照中，`MATCHED_VAR_NAME` 格式原生为 `RESPONSE_HEADERS_NAMES:regex(^X-Basket$)`，Rust 为 `RESPONSE_HEADERS_NAMES:/^X-Basket$/`；66/66 完整观察不同。分别见两份 count Gap 记录，不属于本修复。

## 限制与遗漏

只测试本地普通合成 ASCII 水果标签及 pass/log；未覆盖原始完整私有夹具、phase 4/5、完整 audit sink、任意字节 msg/tag、并发、sanitizer/Miri、§6.4、官方/CRS 测试、随机对照、外部流量、插桩、干预或安全测试。原始 stderr 保留，但非确定性标识不参与消息/TX 字节比较。无依赖变更；不声称 advisories 清洁。阶段返回值不被当作干预结果。

此 Rust 修复不改变 `unsafe`，但响应候选顺序仍与 `variables::collection_indices` / `modsec_header_indices` 路径有关。需要当前 head 的 §6.4 逐对象证据；旧 PR #923 报告不可代替。§5.1 要求的独立主线复验也仍待执行。

## 后续主线集成（不是新的原生配对运行）

作者将公共主线 `1e40bc75ac8961c8f5174e39a0794acd00ea228a` 集成于检查点 `bbf3932bcb2be50536c3be5f99ddd085e53764c2`，随后在 `8c5f32f0df6cdb4338ea4f895c8ccf098fa6937d` 检查点保存上下文顺序集成修正。该较新主线包含独立合入的 #1098 自有、已初始化类型化状态路由。功能保留该路由及资源/宏展开上下文；未增加 exception-as-`Result` 桥接，也未整体替换 evaluator。相对该主线父提交，功能生产文件为 `crates/modsec/src/evaluate.rs` 和 `crates/modsec/src/state.rs`；相关断言仍位于共享的 `early_response_headers` 测试目标。

在检查点 `8c5f32f0df6cdb4338ea4f895c8ccf098fa6937d` 上，作者命令/结果：禁告警锁定依赖 `cargo test -p modsec --test early_response_headers` 通过 12/12；禁告警锁定依赖精确 `cargo test -p modsec --test phase1 three_independent_transactions -- --exact` 通过 1/1；禁告警锁定依赖 `cargo build -p modsec` 通过；禁告警库 Clippy 通过；`cargo +nightly fmt --all -- --check` 通过。该集成复验仅为 Rust 自测，不更新上述原生配对观察。重建夹具限制以及独立未解决的谓词/计数名结果保持不变。不声称已完成当前主线独立验证、当前 head §6.4 放行或合并决定。

## 当前主线直接配对复验

当前主线父提交 `1e40bc75ac8961c8f5174e39a0794acd00ea228a` 与候选 `cfe96a59bcfcaf11cff1d948f6c829990440a0d1` 的精确重建配对运行已归档于 `current-main/`。其中包含 README、固定脚本、工具链记录、校验和、原始输出包及精确 MSG/TX 比较器。两个源码版本和两个客户端使用相同的公开报告来源重建输入；未恢复原始私有完整夹具。

标签 MSG/TX 完全一致：父提交 46/66，候选 61/66；新增的 15 项一致属于保留 logdata 关联范围。候选仍有 5 个标签差异，均为正则匹配名拼写；TX 一致，不是大小写变体规则缺失。此前单独记录的 count-pattern 数值（Rust 0、原生 1/2）在当前主线父提交及候选的重建矩阵中均未出现：仅数值 count 记录 66/66 一致。包含名称的 `counts` 记录仍因独立的 `RESPONSE_HEADERS_NAMES:regex(^X-Basket$)` 与斜线正则显示差异（及对应 TX 名字段）而不同；count 名称格式仍须单独追踪。重建的 `case-variant` 谓词观察在当前主线父提交与候选也一致。此变化不是 T-1923 所致：在集成主线父提交上已存在。原始完整 count/label 私有输入不可用，故保留历史报告与 Gap，不能宣称精确重放或独立关闭。

现在还在当前父提交和候选上重建并运行了精确公开源码来源，而不只是较小的 22 用例构造矩阵。其 35 条规则标签配置和 9 条 count 配置各运行公开的 12 个事务。MSG/TX 精确相等：标签从 26/36 到 36/36；count 两版本均为 36/36。固定提取/重建脚本、原始输出、精确比较器及限制见 `current-main/public-recovery/`。未访问或恢复受限私有夹具，不声称覆盖不可见的私有字节。

## 精确已发布提交的配对观察（参与实现团队的 Designer）

Designer 5582 对已发布检查点 `ea2a5e209b61b914c1d19b9211730fe1500d4dac` 的 source-only 测量报告和归档保存在 `ea2a5e2/`（源码/原始结果归档 SHA-256 `896731c6732b129f7e0794d09ffdfedb0ef9897139440ee2f8661c553d34594e`；源码 artifact `2e3c163e-17ac-4166-983c-7d02a4dde4e2`；报告 artifact `1c9c7b95-3697-4c51-9d41-ffd3d8f0d677`）。这是参与团队证据，不是独立验证或 §6.4 放行。归档包含五种源码配置（wildcard 回归、anchored、literal、value-selective controls）、共享物理合成输入、源码脚本/客户端、原始 stdout/stderr 和规范化记录；不含可执行文件或历史私有输入。

精确 mixed-case wildcard 用例中，两种实现均选中 `RESPONSE_HEADERS:X-Basket=nectarine`；所选 TX 名称/值也有精确断言。literal 对照选择 `RESPONSE_HEADERS:x-basket=kumquat`；反转重复值后 wildcard/anchored 变为 kumquat，literal 对照变为 nectarine。值选择对照区分 kumquat、nectarine、pear 和不匹配。参与者报告记录 11 个合成水果事务、三个快照、十轮配对进程（1,650 个配对快照），在此范围内有序 message ID/text/tags/logdata 与选定 TX readback 一致。这些是有限的确定性测量，不是随机覆盖或广泛兼容性结论。报告明确未声称新增 Clippy/fmt/workspace/§2.1/Safety 检查。未使用原始历史私有输入。
