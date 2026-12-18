# SecAction 文档末尾普通消息（T-2773）

## 设计与范围

基线为 `379b3ee767946ed2289452350cab37f154405961`；生产修复及永久回归为
`18d0b651362982f72d5b9021e946a1c35a98d36d`。本任务修复 T-2765 独立发现的
五个加载／消息差异，不声称 #1315 引入了回归。原独立报告保存在 `source/`；完整
原始证据为 artifact `e7f44cd8-9d6b-4af5-acb8-dd61375a51ac`（散列见 Gap）。
两个原始 artifact 最初无法访问，授权后下载并核实散列；访问或客户端构建故障不作为
引擎行为结论。

原版 v3.0.17 扫描器允许普通消息在外层动作双引号未闭合时到达 EOF。
`inputs/min-open-msg-eof.conf` 是原始 29 字节示例
`SecAction "id:276501,msg:plum`，末尾没有换行。原版加载一条无条件规则并记录
`plum`，Rust 基线拒绝。LF／CRLF（包括末尾空行）属于消息内容。补上外层双引号
恢复正常定界行为，不保留行尾。未闭合的内层单引号消息为相关路径：存在的外层
双引号及行尾也属于消息。这不代表任意残缺声明都应被接受。

继续使用已有生成式 PEG 动作解析器，识别完整前缀动作及有界普通末尾消息；生成式
语句语法只允许这一类开放外层候选。加载器依据原始来源验证物理 EOF，随后降低为
消息元数据，不合成可执行语法或插入引号再解析。前缀仍由真实编译器验证：非法
ID／阶段、未知动作及裸数字后的单引号边界仍报错。仅剥离实际外层定界符，不能
删除任意数量的首尾双引号。数字自由文本验证先于消息处理。公开 API、运行调度及
依赖不变；PEG 已在项目采用，没有新增手写 Lexer／Parser。

支持的普通标签子集不含空白、宏、转义、嵌入引号、冒号、逗号或控制字符；物理
行尾由来源信息另行保留。一般跨行消息所有权、Include／组合来源以及更广泛的
元数据语法仍待验证，不计通过。没有检测器输入、安全探测、外部流量、插桩、
上游输入修改、官方全套测试或随机数量声明。

## 复现与观测

在待测版本的干净检出中运行：

```sh
bash verification/open-secaction-message/reproduce.sh /tmp/t2773-pairs
python3 -B verification/open-secaction-message/test_compare.py
cargo test -p modsec --test rule_origin open_secaction_message --locked
cargo test -p modsec --test rule_origin --locked
cargo test -p modsec --test message_logging --locked
cargo test -p modsec --test phase1 --locked
```

27 个原始完整输入逐字节来自独立证据，包括数字尾部极值、单引号／溢出错误、闭合
引号及阶段控制。作者复现基线为 **22 一致、5 差异**，修复后 **27 一致、0 差异**。
`evidence/before` 和 `evidence/after` 保存双方原始 stdout／stderr、规范化、摘要、
输入散列、运行时版本、动态链接、编译器及附录 A 压缩包散列。这些是作者观测，
不替代独立关闭结论。另有 `fresh-*` 普通标签、前置完整 msg／logdata、可选内层
单引号、外层双引号、LF／CRLF 和编译错误变体；扩展证据单独保存，不替换原例。
扩展运行 **58 个完整输入，58 一致、0 差异**。完整原始结果为 artifact
`c2c837a0-403f-41d2-9600-78004dd92c95`，SHA-256
`812b0dd025f9fe1386b95df1d20947352428e692d80fd95d38a702a10ad4c90c`；
仓库索引为 `evidence/expanded-summary.txt`。包含原诊断夹具，Rust 公开客户端的
加载条数包含其 ID 71001。独立 Rust 客户端随后仅格式化，无语义变化。发行归档中的
483 个源码／头文件／扫描器文件与安装源码字节一致，详见
`evidence/native-source-integrity.json`。

继承 T-2765 的自包含公开客户端，使用未修改的已安装 v3.0.17 及 Rust
Engine／Transaction API。每个完整配置加载一次，复用规则集依次执行全新
HEAD／GET／HEAD 事务，经过五阶段，干预后停止。比较加载条数、有序规则 ID／
消息、logdata、revision、version、severity、accuracy、maturity、TX.fruit、阶段
返回及干预。原版回调和保留消息日志均保存。规范化解码原版 `\\xNN` 与 Rust 字符串
转义，排除时间戳、unique ID、主机名、来源诊断措辞等非确定上下文；按事务和阶段
关联消息，不合并事务身份。None／空值及缺省数字映射到原版空值／零。夹具无 tag、
重定向和持久化集合；适用配置明确关闭审计，不声明审计接收端覆盖。拒绝错误无需
逐字一致。缺失加载输出或错误阶段返回使工具失败；已知答案／错误控制还证明不同
消息不会被判为一致。

## 工程及安全清单

没有新增／升级依赖，Cargo.lock 不变（§6.2）。全部生产改动都是安全 Rust 解析／
降低逻辑。直接受影响的项目自写 unsafe／FFI 对象为 **无**；间接受影响对象为
**无**：新增接受的声明使用已有无条件 pass／log 路径及自有消息字符串，不引入
检测器操作符、header bridge 调用、新缓冲区契约、指针／长度转换、线程／生命周期
契约或 unsafe impl 修改。前缀动作仍用原验证及执行路径。不能仅因普通消息渲染就
将未变的检测器／头部封装视为受修改。此为作者影响清单，不是其他 unsafe 代码的
Safety 放行。若审查发现受影响对象，合并前须安排专职 Safety 及第二 Reviewer。

交付分别记录受影响测试（含 §2.1）、干净来源锁定构建、nightly fmt，以及全目标
受影响 Clippy（`-D warnings`）日志。生产相同、仅文档／证据不同的版本可复用先前
结果；改动或失败步骤必须复测。不覆盖编译标志、不删除 target、不运行 Cargo
clean。覆盖率阈值在最终验收强制，本次不声称测量。Gap 保留开放，等待独立集成复验。

### 依据原始原版输入修正既有断言

首次受影响 crate 测试停在
`ordinary_action_diagnostics::diagnostic_recovery_does_not_admit_malformed_or_change_quoted_commas`：
原断言要求拒绝 `SecAction "id:71001,phase:1,pass,log,msg:'fruit"` 加 LF；
未经修改的原版接受并记录 `fruit"` 加 LF。原输入保存为
`original-diagnostic-open-message.conf`，在改断言前加入公开对照。回归现改为断言
真实消息。既有引号内逗号、空动作、尾逗号、数字、闭合引号及其他错误断言均保留。
首次失败记录保留在 job `job-0000000000004790`、artifact
`2c0ec216-7b7f-42d3-b480-d1af99c07357`；其中成功的 fmt／Clippy 单独记录，不能
声称该轮全通过。修正后另跑完整测试。这没有修改上游输入或预期，也没有把适配器
故障当成引擎差异。
