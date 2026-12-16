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
