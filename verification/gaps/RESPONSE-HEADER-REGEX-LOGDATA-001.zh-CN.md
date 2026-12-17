# RESPONSE-HEADER-REGEX-LOGDATA-001

- **类别/状态：** 可观察语义差异；T-1923 已提交有范围限制的实现，仍待独立审查及主线集成后复验。
- **范围：** 普通、单一 `RESPONSE_HEADERS:/.../` 选择器匹配多个重复响应字段时保留的展开后 `logdata`。不改变单独可观察的 TX 重放、消息、ID、标签、选择器谓词、计数或 readback 路径。
- **发现来源：** PR #923 公开评论 #7779953515；评论报告的产品检出版本为 `e505ad1c3466b3281ef2cad57bacf11507e62161`。本次修复的任务共同基线为 `e2ffdc5000108ad951f5d5de7d3b9c5760877522`。

## 复现与观测

公开报告中的规则原样保存在配对证据夹具中：

```apache
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@rx .*" "id:893209,phase:1,pass,log,msg:'p1s9',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s9',setvar:TX.p1s9=%{MATCHED_VAR},setvar:TX.p1s9n=%{MATCHED_VAR_NAME}"
```

响应字段依次为 `X-Basket=kumquat`、`Content-Type=text/plain`、`X-Basket=nectarine` 时，未经修改的已安装 v3.0.17 与修复前 Rust 基线均保留 ID 893209，且 message、tags、TX 值和名称相同（`nectarine`、`RESPONSE_HEADERS:X-Basket`）。原生 logdata 为 `RESPONSE_HEADERS:X-Basket=nectarine`；修复前 Rust 为 `RESPONSE_HEADERS:X-Basket=kumquat`。反转重复字段的物理顺序后，原生和候选版本的 logdata 为 kumquat；字面量选择器对照仍为 kumquat。重构的 X-Note 对照则为原生/候选 lychee、修复前 Rust quince。以上均为普通合成水果标签的 pass/log 观测。

参与设计者的基线/候选配对源码、夹具、原始结果、比较和重现命令保存在 `verification/gaps/evidence/T1923/paired.tar.gz`（SHA-256：`07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`）。报告明确说明：除公开打印的规则及公开输入描述外，其余用例均为重构/新建。原始私有的完整 35 规则、12 行、36 个快照夹具不可用，因此该证据**不能**证明原报告的全部 10/36 个快照。

参与者使用同一物理配置、TSV 用例和 key 文件分别驱动两个独立客户端；已安装且未经修改的 pkg-config/runtime ModSecurity v3.0.17（`/usr/local/lib/libmodsecurity.so.3.0.17`；参考归档 SHA-256：`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`）。基线和候选各有 66 个标签快照：完全一致从 46/66 提升到 61/66；此前仅 logdata 不同的 15 个快照均已修正。在实测的候选用例中，所有共有消息的 ID、文本、展开后 logdata 和有序 tags 均与原生一致；TX 值、ID/message/tags 以及原生输出均与基线相同。仍有五个快照因单独记录的大小写变体谓词现象而不同（见 `RESPONSE-HEADER-PATTERN-CASE-ASSOCIATION-001`）；计数现象另见下方两个独立记录。完整证据文件包含命令、来源、版本、输入、原始输出和比较细节。

## 根因与实现

`crates/modsec/src/evaluate.rs` 中普通保留 logdata 的展开原先使用标量 `matched` 上下文。对实测的重复正则选择器用例，该标量上下文不同于原生保留 logdata 和 TX 效果使用的最后一个成功值上下文。修复仅在非规则链的普通规则、多个成功值、单个斜杠分隔 `RESPONSE_HEADERS` 选择器同时成立时，针对保留 logdata 宏展开选用 `matched_values.last()`。字面量选择器、单候选规则、规则链、TX 重放、message 文本、tags、IDs 和事务 readback 保持原上下文。回归用例已加入共享 `early_response_headers` 测试二进制。

## 复现与检查矩阵

在同时包含所记录版本的检出中，将 `paired.tar.gz` 解压到私有临时目录。内含 `baseline/reproduce.sh` 和 `changed/reproduce.sh`；脚本分别导出准确 Rust 提交，使用 `c++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` 编译独立 C++ 公共 API 客户端，使用 `cargo build --locked -p modsec --example probe1923` 构建 Rust 公共 API 示例，并让两端读取相同物理夹具。比较字段为保留的 ID/message/logdata/tags 和 TX 值/是否存在。脚本不会规范化并抹掉字段差异；阶段结果均保留且不相互等同（原生返回 1，Rust 为 `Continue`）。

候选版本 `4796d030d07de335d6ab880f95bb4c0a9969786c` 的 Rust 检查：

| 命令 | 配置/范围 | 结果 |
|---|---|---|
| `RUSTFLAGS='-D warnings' cargo test -p modsec --test early_response_headers --locked` | 干净 scratch 检出，仅复制两个已提交变更文件 | 通过，10 项 |
| `cargo test -p modsec --test early_response_headers --locked` | 主工作区 | 通过，10 项 |
| `cargo test -p modsec --test keyed_response_replay --locked` | 主工作区 | 通过，1 项 |
| `cargo test -p modsec --test phase1 --locked` | 主工作区；含 §2.1 及引擎正常/边界/错误用例 | 通过，93 项 |
| `cargo test --workspace --locked` | 主工作区，集成版本 | 通过；全部 unit、integration、doc tests |
| `RUSTFLAGS='-D warnings' cargo build --workspace --locked` | 干净 scratch 检出 | 通过 |
| `RUSTFLAGS='-D warnings' cargo clippy --workspace --all-targets --locked` | 主工作区 | 通过 |
| `cargo +nightly fmt --all -- --check` | 主工作区 | 通过 |

配对包中的设计者复现和作者复跑属于参与实现团队的证据，**不等同独立主线验证、独立审查、安全证据或 Gap 关闭**。§5.1 要求集成后继续独立验证。

## 局限及相关对象

范围仅为本地合成 ASCII 标签：无完整原始私有夹具、phase 4/5、完整 audit sink、任意字节 msg/tag、并发、sanitizer/Miri 或 unsafe 专项测试。未运行官方语料、外部流量、插桩、干预或安全测试。计数差异和大小写变体谓词差异仍未解决，不得与本 logdata 修复混为一谈。未更改依赖，也未添加生产 native 链接。

未修改 `unsafe` 代码或契约。响应候选/顺序路径与 `modsec::variables::collection_indices` 及其 `modsec_header_indices` FFI 调用/本地 helper 存在间接关联；该 helper 已为 plural metadata 提供集合顺序。当前 head 仍需针对该受影响路径完成 §6.4 逐对象验证；PR #923 的旧报告 #7777648362、#7777719350 仅为旧版本清单/证据，不构成当前 head 的放行结论。

最终公开源码转录保存在 `verification/gaps/evidence/T1923/original-public-repro.md`，逐字来自公开 #923 评论 #7780760202（补充 #7779953515）。它保存精确公开规则配置、12 行 TSV 用例、keys、原生和 Rust 观察客户端、比较脚本、全部 10 个标签及 20 个计数差异快照、历史命令矩阵和局限。产品集成 SHA 为 `e505ad1c3466b3281ef2cad57bacf11507e62161`，关联 PR head `188b3cb8216c49f96d0a5b6e643f24f918a48d8` 并非产品 SHA。转录不是新运行；配对归档仍属参与者证据。原始最终归档 `3cdeb35f-4859-450a-8e68-9c586753b2f7`（SHA-256 `297cf87f0fd9e94f9f9508d485449792bc52e8df64af0fce563ccd41ead4a841`）的受限二进制内容未被访问。

共享 `early_response_headers` 测试二进制包括锚定重复/反转与字面选择器、更宽 `/^X-.*$/` 正则比较、大小写不同重复项谓词、fresh/延迟/阶段附加、空值/缺失值及独立正则名称计数和字面计数断言。当前 Rust 的谓词/计数结果仅作为回归固定，不宣称与原生兼容；对应 Gap 仍未解决。未断言 `*` 目标选择器语法。

## 公开来源对账与端点复测（2026-12-17）

起始公开夹具位于 PR **#923** 评论 **#7780760202**（并非本 PR 评论）。完整转录及应用保存在 `verification/gaps/evidence/T1923/original-public-repro.md`：两个原始配置（35 条 label 规则、9 条 count 规则）、按序排列的 12 个 TSV 事务、观察客户端、比较器及历史观察。PR #962 评论 **#7794442487** 指明该来源，并报告于 2026-12-17 对精确提交 `ed12e3fdc1923a15baa2013c55ebfb7e0f4491f4` 完成的参与者测量。两端使用相同物理配置/TSV/key 文件，每配置 12 个事务；参照为未经修改的已安装 ModSecurity v3.0.17，并按公开比较器比较有序 MSG/TX 记录（不规范化值、名称、消息、tags 或顺序）。

该报告测得 label 快照 36/36 相等（2,997 条 MSG/TX 记录），count 快照 36/36 相等（2,916 条记录）。它逐项核对原报告十个 label 差异快照：此前 `X-Note=lychee`/`quince` 和 `X-Basket=nectarine`/`kumquat` 的保留 logdata 差异，在两端均显示原生值；对应 TX readback 仍为 `lychee` 或 `nectarine`。字面量 `X-Basket` 对照仍为 `kumquat`；wildcard/锚定名称为 `nectarine`；空值存在且与缺失不同；延迟附加的 phase 1 和新事务不继承 selector 值。在此测量范围内 IDs、消息文本、tags、TX 记录和顺序一致。另有四个事务（每配置 12 个快照）覆盖三重重复、反序、单值及 fresh 对照，两端一致。这些是合成水果标签上的端点观察，不证明本 PR 导致所有计数结果，也不表示重新运行了原始私有二进制夹具。

计数与 logdata 修复分开处理。测量逐项检查原先 20 个 count 差异快照；attached total/literal/anchored-name selector 阶段总数分别为 original `3/0/0`、positive `2/1/1`、negative `2/1/1`、duplicate `3/2/2`、empty `2/1/1`；missing/fresh 及 delayed phase 1 为 `0/0/0`。三重重复对照为 `4/3/3`，单值为 `2/1/1`。报告称此端点的 count 日志和 TX 与公开原生描述一致，但明确**未将计数对齐归因于本 PR**。count/count-name 范围仍独立未解决；本记录不关闭该 Gap，也不宣称所有 Gap 已关闭。

独立 Safety 报告为 PR #962 评论 **#7794538025**，同为精确 `ed12e3f…`。它列出 typed CXX 声明/传输、本地 `header_indices` 及受影响安全投影路径，提供有限的普通安全消费者证据，并明确异常/失败、平台及穷尽生命周期条件未测。该证据并非 §6.4 全面放行。集成父提交 `8b9b4ec8f10e32ef3632894ed027073204df4603` 已包含合并 #1017 的 typed CXX 路径；任务比较基线为 `e2ffdc5000108ad951f5d5de7d3b9c5760877522`。本 PR 并未重新引入旧 raw ABI，也未修改已导入桥接。不同的大小写变体谓词仍未解决（此前配对矩阵中的五个重建快照）；原始夹具端点 36/36 结果不解决该项。

来源：公开 #923 评论 #7780760202；PR #962 评论 #7794442487、#7794538025。#7794442487 链接不可变 artifact `454c1db7-c0d7-46e2-9db2-2916a4338972`，报告包含来源、命令、观察和限制。参与者测量不替代主线独立验证，不构成安全豁免，也不关闭独立 count/case Gap。
