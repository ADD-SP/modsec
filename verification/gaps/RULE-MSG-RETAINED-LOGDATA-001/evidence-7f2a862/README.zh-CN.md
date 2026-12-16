# T-1645 参与设计者实测证据（非独立复验）

本材料由 agent-3933 为作者提供，不是独立审查、验收或合并结论。仅使用本地合成水果标签和普通 pass/log 规则；没有产品修改、GitHub 写入、插桩、干预测试、网络流量或外部交互。归档仅含客户端源码、规则、命令、环境与原始/规范化结果，不含二进制或构建产物。

## 固定版本和复现

修复前为所测提交的真实父提交 `b77a77e84b5f3adcb8bb92b04588c004d7c7e82e`；修复后严格为要求的 `8369e7f3bb70c281f19bee266106cec985d7f045`，不代表作者后续版本。原始发现引用为 #845 的 #7761643626，报告版本 `81cbf7b0451a09456845f4fcbbb37234bbe7f1c0`，本次没有额外构建该更早版本。

原版公共 native 接口是本机 `/usr/local` v3.0.17，pkg-config 和运行时接口均确认版本。官方压缩包 SHA256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；其 src/headers 共 494 个源文件与本机参考源目录全部一致。库沿用预装未修改版本，本次仅在 scratch 新编译 C++ 客户端；未重建 native 库。Rust 从两个固定 Git archive 导出，仅在各自临时目录中添加公共 API 客户端 example；分别使用全新 `/tmp/t1645-target-before`、`/tmp/t1645-target-after`，`RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1645_measure`。三次构建分别成功；日志独立保存，没有声称执行测试套件、Clippy、fmt、覆盖率或 advisory 工具。

在干净等价环境将本归档解到 `/tmp/t1645-measure`，设置 REPO（默认 `/workspace`）为含固定 Git 对象的仓库，然后运行 `bash /tmp/t1645-measure/reproduce.sh`。具体编译命令见 build.sh，执行命令见 run.py，所有环境版本、组件、变量见 environment.txt。环境为 Debian 13.8 x86_64、Rust/Cargo 1.100.1、C++ 14.2.0。原版 configure 参数为 `./configure --prefix=/usr/local --disable-static`。

原始最小输入位于 `/tmp/t1645-measure/fixtures/00-exact.conf`，内容为 SecRuleEngine On 及 975930 PATCH 普通 pass/log、msg longan、logdata `self=%{RULE:msg}`。19 份文件均由三个客户端读取同一个绝对物理路径。READ 的长度和十六进制逐份断言相同；路径与 SHA256 在 fixtures-manifest.json。每份规则只加载一次，依序创建独立 PATCH、GET、PATCH 事务；URI /fruit、HTTP 1.1、无请求头/体。native 严格使用 processURI(uri,method,version)，读取公共 tx.m_rulesMessages 的规则 ID/message/data 及公共 TX 集合；Rust 使用公共 Engine/Transaction/messages/tx_get。没有 sockets 或外部请求。

## 实际结果

- 原例 native 阶段成功（返回 1），保留 **longan / self=**，不是 self=longan。父版本 Rust 返回 State InvalidMacro RULE:msg、无事件；要求的 AFTER 返回 Continue，却保留 **longan / self=longan**，仍不兼容。
- 新 ID 字面消息 lychee、现存 TX 模板 fruit-pear、缺失 TX 模板 fruit-、先前事件 previous-apple 后的 current-pear：native 对当前规则的 retained logdata 中 RULE:msg 一律为空；AFTER 错误填入当前消息。无 msg 或展开为空的 msg 时 AFTER 偶然一致；父版本仍报同类错误。
- 字面 logdata self=rambutan 三端一致。
- 同一规则的 setvar RHS `%{RULE:msg}` 读回 quince 或 fruit-pear，但 native retained data 为 self=;copy=quince 或 self=;copy=fruit-pear。赋值和保留事件元数据属于不同上下文。父版本先在 logdata 失败，copied 未出现，不足以证明其赋值功能错误。
- nolog 赋值 guava，以及额外三份仅赋值控制（literal/template/absent）三端均一致，TX.copied 分别为非空或“存在但为空”；后续普通日志见证和尾规则继续执行。
- 声明 rev 7 的 RULE:rev 在 retained data 为空，三端一致；REQUEST_METHOD 展开 PATCH，三端一致。因此不能使用全局空回退。
- REQUEST_BASENMAE：native 加载拒绝，两个 Rust 版本均接受加载、匹配时返回强类型 InvalidMacro；RULE:unknown：native 展开空，两个 Rust 版本均强类型 InvalidMacro。这些现存差异均如实保留，未算通过，不能因错误相似就归为本项根因或削弱未知宏错误。
- 每个成功加载夹具的 GET 均成功、无事件且 TX 不泄漏；两个新 PATCH 在各端的结果、事件和 TX 完全一致。变体的 plum-tail 后续普通日志证明阶段继续。精确原例没有人为加入尾规则。

全部结果表见英文 README.md 和 summary.tsv；normalized.json 保存每事务记录。raw 保存标准输出/错误/退出状态、原版警告日志和构建日志。共 19 份输入、57 次执行；native 一个加载拒绝，因此 56 次成功加载、168 次阶段处理尝试。客户端会记录语义错误后以 0 退出，不能仅凭退出码判通过；normalize.py 断言实测分辨能力、fresh/miss 及七组一致控制成功。native headers=1 仅代表公共 API 处理成功，不等于 Rust 数字枚举，未查询 intervention。只观测阶段一、保留消息及指定 TX，未测审计日志/响应阶段/完整日志 sink。

规范化将消息字节 hex 转回字符串，保留 ID、顺序及 TX 缺失与空的区别。native 空消息字段与 Rust None 消息字段仅在客户端显示为空；不修改产品。警告中的随机 ID/时间等保存在 raw，但不作为消息正文比较。事务索引 0/1/2 保持关联，不合并不同事务。

只读源代码佐证：log_data.cc 用不传 rule 的 runtime string evaluate；RunTimeString::evaluate(t) 转到 evaluate(t,NULL)，而 RULE:msg 的读取需要当前 rule。原始行号摘录见 native-source-references.txt。源码读取不代替实测，未插桩。

## §5.5 去重建议

复用既有 **RULE-MSG-RETAINED-LOGDATA-001**，不要为同一个 retained-logdata 问题新建重复 Gap。要求的 8369e7f 文档和回归断言把 native 写成 self=longan，已被实测推翻，须更正。所测提交状态应为 **OPEN / 修复未完成，参与者实测，仍需独立复验**。修复前错误已确认；尝试修复却产生错误的非空元数据。保留本归档全部用例和原始结果，不能据参与者证据关闭或推断后续版本结果。

已有 RULE-MSG-READBACK-001、T1460-rule-metadata-rhs 的赋值范围作为相关保护控制，不据此宣称同根因。未知宏控制分别记录既存范围，不能只因 InvalidMacro 就归并。本次未改动 #845 赋值、#821 plural matched values、T1637 主事件选择，也未完整验证其所有能力。

## 依赖与限制

未新增/升级依赖、未引入生产 FFI。保存两端原 Cargo.lock。离线 cargo metadata --locked --offline 成功，dependency-sources-licenses.tsv 保留解析出的包源与许可证声明（并非法律审核）；native 源许可证和 Rust workspace 声明为 Apache-2.0。离线上游 CHANGES 中已有公开 advisory ID 已核对并保存；本机无当前 advisory 数据库/发行版 changelog 缓存，任务禁止网络/外部交互，因此未检查外部新公告，不宣称全面安全或依赖年龄准入通过。cargo audit/deny 可选，未运行；无安全测试或公告复现。

范围仅普通非链 phase-1 pass/log。未测完整回归、更新动作排列、链继承、持久集合、响应、plural matches、主事件选择或后续提交。此为源证据交付，产品修复、永久仓库回归和独立复验均由作者/后续角色负责。
