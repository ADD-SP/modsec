# T2791：243 个原始 REG 用例双端实测

这是参与实现者的证据，不是独立审查、Safety 或验收结论。
实测工具版本 `bf319accd993a3824c3943d7e07d502ef96e8221`；引擎基线
`18c88b7a2ca25d455ef21c3a206d0034df72f23b`。没有修改生产代码、Rust/C++
客户端、依赖、锁文件或官方预期。英文报告中的命令、摘要和归档路径同样适用。

## 设计与基线

在 #1332/T2774 的 117 对实测上扩展，不替换输入。单独保存原始 JSON 数字的
词法串，因为上游 YAJL_GET_NUMBER 把此串传给 processURI。双端现在接收完全相同
的串（含小数精度和指数拼写），而非 Python 浮点格式化或旧的空默认值。
无词法证据时仍 HELD。原 Rust-only execute.py 的准入范围未改变。

新增准入限于普通内存变量、带引号 ID、空动作、转义操作符文本、TX 点选择器、
标记、规则移除、有限体大小配置和白名单事务控制。没有新增操作符/转换族，也不
执行 Include、钩子、外部资源、持久化、文件操作符、multipart、审计目的地或网络
流量。这是保守的显式选择准入，不是通用沙箱；未知效果继续 HELD。

探索运行发现原生调试日志含 URL 解码后的非 UTF8 字节。适配器严格 UTF8 解码
错误地把已执行用例标为工具故障。修复使用 surrogateescape 无损传输，送入未修改
的字节型 PCRE2 匹配器前反向编码；原始十六进制输出仍保留，不替换字符、不伪造
日志、不改断言。新增字节主题已知答案控制覆盖此回归。

## 实际结果

- 保留 **198 文件 / 780 原始记录**。case ID、源摘要、输入、元数据、预期对象
  均不变，核对记录见 preservation.json。
- 选择 79 个功能文件，**实际双端尝试 243 个原始用例**，含之前全部 117 个，
  **新增 126 个**：13 个之前因版本数字映射 held，8 个动作准入 held，4 个变量
  准入 held，101 个之前未选择。
- 最终干净运行无进程、帧或断言工具故障。
- 原生原始用例断言：**243 passed**；Rust：**20 passed / 45 failed / 178 HELD**。
- 显式原始断言：原生 439 passed / 8 not reached；Rust 188 passed / 9 failed /
  178 HELD / 72 not reached。
- 单列上游默认断言：原生 744 passed / 24 not reached；Rust 588 passed /
  36 failed / 40 HELD / 104 not reached。
- 189 对均完成加载和双端阶段序列；188 对阶段干预及最终宿主状态一致，1 对为
  原生 200 / Rust 403。普通保留消息投影 178 相同、5 不同、6 因破坏性记录分类
  缺失而 HELD。
- 8 对均拒绝加载；36 对原生接受而 Rust 拒绝；10 个原生事务在 Rust 后续宿主
  输入附加时遇到 TooLate 错误，执行不完整。
- **537 原始用例未执行、全部 HELD**：455 未选择、45 multipart/文件效果排除、
  24 动作限制、10 规则限制、3 资源条件。选择文件不代表执行其中全部记录。

原始执行命令退出 **1** 是真实 Rust 断言失败，不是工具故障。每项成功/失败断言
均保留实际主题和判定；未到达分支不算通过。非空 Rust 有界调试/缺失错误流断言
仍 HELD，不能通过删断言、伪造原生日志或把部分正则命中算完整日志兼容来消除。
没有证明或豁免内部专用断言，不声明全套完成或兼容。

## 根因与永久反例

`verification/gaps/REG-ORIGINAL-SLICE-002.json` 按原始 ID 索引所有加载差异、
状态/消息差异、宿主边界和解析诊断待调查项；复用既有 allow/block-default Gap。
原始输入、规则和双方结果见归档 results.jsonl。

- SecRule 缺少 ctl:ruleEngine 分派（包括 DetectionOnly）；辅助函数也仅支持
  DetectionOnly 而不支持 On/Off。target-by-ID 无可执行分支；这些与 tag 成员过滤
  根因分别登记。
- tag 目标移除比较整个选择器文本。裸 ARGS 不等于 ARGS:pwd，其被排除成员仍能
  触发 Rust 拒绝，导致唯一原始 200/403 差异，不是仅日志差异。
- 5 个消息/tag 投影在宏结束后的 `%` 上不同：Rust 保留 0x25，原生消费此字节。
  普通方法宏最小化也复现。具体解析/扩展修复仍开放，未插桩原生。
- AUTH_TYPE、REMOTE_USER、OUTBOUND_DATA_ERROR、URLENCODED_ERROR 分别缺少编译
  能力；SecAction status/block 和实测 SecRule multiMatch 组合也分别登记。
- 10 个早期干预事务不能按原始时序完成 Rust 输入附加。不能提前附加输入以掩盖
  此公开 API/宿主边界；保留不完整，不算完整差异对照。
- 8 个原始解析错误正则失败但双方均拒绝；拒绝原因语义等价性逐例仍未裁定。

minimized.json 含 4 个普通最小反例，已在干净容器双端实测。原始帧和结果见归档
minimized-results.jsonl；不计入 243 原始数。均待独立复验，不由自测关闭 Gap。

## 复现与来源

归档 `paired-evidence.tar.gz` SHA-256：
`309adabdbb069e6e64196f20a8e72a63804b21e87b394575890f6826cb27e0ef`。
results.jsonl SHA-256：
`a6ed172862b039bf843a94ad3753673e2ce8c28bf6b2a276b96bf1f5cd63aa05`。
归档保存全部 780 记录、已选原始字节、帧、原始输出、断言主题、客户端源码、选择
清单、最小化输入/结果、manifest 和检查日志；不含二进制，应从源码重建。
manifest 固定编译器、平台、官方归档、未修改运行时 whoAmI、动态链接、源码与
二进制摘要、锁文件和白名单环境。无原生插桩或外部流量；原始归档和预期未变。
原生非确定事务 ID 原样保存，不声称完整日志归一化或调试流相等。

复现使用英文报告命令，固定 bf319acc 完整 SHA，执行 locked Rust build，再运行
paired.py、原始根目录、已提交 selection 和全新输出目录；预期退出 1，须检查逐例
结果。最小化复现把 minimized.json 单独复制到新临时目录，将其作为根目录，并把
`--selection` 替换为 `--execute-file minimized.json`。这些合成反例不属于官方原始
输入或预期，也不计入原始用例数。

## 检查、排除范围与工程清单

干净容器 `1b07eac4-0233-473c-9394-5984a576b177`，clean=true、
preheated_from=null。先传输与 bf319acc 相同源码，再在最终运行前导入 Git 提交。
初次补丁因缺少二进制历史而在构建前失败，随后改用完整二进制补丁。构建/测试字节
与 bf319acc 相同；继承 Cargo 设置并保留 target。各检查独立记录于 checks/：

| 检查 | 结果 |
|---|---|
| `cargo build -p modsec-reference-regression-replay --locked` 干净构建 | passed |
| `cargo test -p modsec-reference-regression-replay --locked` | 7 passed |
| REG Python test_*.py 正常/边界/错误、已知/错误答案控制 | 39 passed |
| reference-regression Python test_rust_batch.py | 57 passed |
| `cargo run -p modsec --example three_transactions --locked` §2.1 | GET Continue / POST 403 / GET Continue |
| `cargo +nightly fmt --all -- --check` | passed |
| `cargo clippy -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` | passed |
| manifest 中原生 g++ 命令，-Wall -Wextra -Werror，每次新建二进制 | passed |
| 固定 bf319acc 原始双端执行 | 243 尝试；真实断言差异退出 1 |

没有修改生产代码，不声明 workspace 全量引擎或随机数量验证；未测覆盖率百分比，
不作为最终验收。§6.2：没有新增或升级直接、传递、构建或开发依赖，锁文件未变；
已安装未修改 libmodsecurity 仅供验证，不进入生产。

§6.4 完整直接/间接清单：本 PR 无 Rust/C++ 客户端修改；新增或修改 unsafe
函数/方法为零，内部含 unsafe 的安全入口为零，unsafe impl（包括 Send/Sync）为零，
项目 FFI 封装/契约、资源生命周期和并发不变量变更为零。Python 暂存、准入、字节
传输及测试/数据调用未改的公开客户端，没有间接改变项目 unsafe/FFI 对象实现、
契约或不变量。既有引擎 FFI 依赖及封装未变。未识别须专职 Safety 或第二 FFI
审查的受影响对象。
