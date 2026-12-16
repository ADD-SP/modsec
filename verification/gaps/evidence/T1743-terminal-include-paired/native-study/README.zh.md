# T-1743 参与设计者的原版实测

本报告由参与实现团队的 Designer `agent-4153` 提供，**不是独立复验**。仅使用 #878 公开评论 **7766516036** 中逐字公开的 `bilberry-7!` 最小子文件；未获取其他研究材料。未修改仓库、Rust 或原版实现。

## 复现

详细命令、逐字段说明及边界见内容对应的 `README.md`。环境为附录 A 的未修改 v3.0.17、公共 C++ API、C++17、pkg-config、Python 3、Bash。解包到自建暂存目录后：

```sh
cd /tmp/t1743-native-study
LC_ALL=C TZ=UTC bash run.sh "$PWD/fixtures"
LC_ALL=C TZ=UTC python3 provenance.py > provenance.stdout 2> provenance.stderr
cat validation.stdout
```

也可在其他解包目录执行；生成器会仅在自身新建目录内重建绝对 Include 路径。不要传入无关的已有目录。原始树为 `/tmp/t1743-native-study`，原始输入、77 组清单及 SHA-256 均保存在 `fixtures/`，共 82 个物理配置文件。例：`minimal-child-eof-root-lf.conf` 包含 `minimal-child-eof.conf`。`probe.cpp` 为可编译执行的客户端源码；二进制在归档外 `/tmp/t1743-native-probe` 生成，归档不包含可执行二进制、库或目标文件。

## 真实结果

77 个加载组中 **72 接受、5 个未知水果动作按预期拒绝**；每个接受组运行三个全新事务 **PUT /grove、GET /grove、PUT /grove**，共 216 个。`processURI` 参数顺序为 URI、方法、版本。连接参数只是离线合成元数据，无网络连接。请求头、请求体为空；执行连接、URI、请求头、请求体阶段。

最小子文件在双引号后 EOF 时，基准标签确为 `b'bilberry-7!"'`，十六进制 `62696c62657272792d372122`，末尾双引号真实保留。原版有效标签、宿主回调消息及事务保留消息一致：**基准标签 + 子文件行尾 + Include 父文件行尾**。每个行尾独立取 EOF、LF、CRLF。例如子文件 LF、父文件 CRLF 时为 `b'bilberry-7!"\n\r\n'`。直接文件与无 Include 的同字节内存加载仅保留子文件行尾。

**嵌套 Include 从内向外累加行尾**，已测 27 种子/中间/最外 EOF、LF、CRLF 组合；子 LF、中间 CRLF、最外 LF 时为 `b'bilberry-7!"\n\r\n\n'`。完整正确闭合引号的对照始终为 `b'bilberry-7!'`，不含双引号或追加行尾；文件、内存、Include 对照均保留该行为。每组精确标签见 `labels.tsv`。

增强夹具先执行有效标签、TX 写入，再执行末尾子规则，并在第 2 阶段读取 TX。PUT 顺序 ID 为 **91401、91402、91403、91405、91404**；消息为 **apricot、fig、grape、bilberry 标签、pear**；logdata 为 **apricot、apricot-fig、apricot-fig、apricot-fig-pluot、apricot-fig-pluot**。GET 只产生 **91402、91403、91404**，消息 **fig、grape、pear**，logdata 均为 `-fig`。新 PUT 与首个 PUT 完全一致。最小 GET 无消息。每个已执行阶段返回整数 1，但匹配结论来自真实消息和 TX 读取，不由阶段整数推断。

有效标签通过公共规则集合及 `RuleWithActions::msg(&fresh_tx)` 在求值前读取；末尾标签无宏，因此不依赖初始化 TX。宿主使用 `RuleMessageLogProperty` 回调读取 `m_rule.m_ruleId`、`m_message`、`m_data`；另在请求头/请求体后枚举 `tx.m_rulesMessages`。META 中阶段为原版容器槽位，2 对应请求头、3 对应请求体，并非 SecLang 阶段编号。字节以无损十六进制输出，未进行语义规范化。

来源元数据仍指向最小物理子文件第 2 行，嵌套也如此；增强 Include 子文件第 1 行，增强/完整直接规则第 6 行；保留消息来源与 getter 一致。未知 `fruitAction` 加载返回 -1，含三个父行尾的 Include 情况均指向物理子文件第 2 行、第 62 列，报告 Expecting an action；失败后不执行事务。原版仅有整数/字符串接口，不能据此验证 Rust 强类型错误契约。

## 证据、检查及限制

`generate.py`、`probe.cpp`、`run.sh`、`validate.py` 保存生成/编译/执行/实质断言。`native.stdout` 保存全部原始字段；`native.stderr` 为空；编译 stdout/stderr 为空。`validation.stdout` 保存所有标签、顺序、数据、全新事务、来源和错误路径检查结果。`provenance.*` 保存仅允许的版本、构建设置、库散列、来源与许可证信息，没有完整环境、缓存或凭据。

C++17 warnings-denied 编译、原版运行、Python 已知答案验证、修正后本地来源验证分别 exit 0。初始来源检查误以为全部安装头文件均来自 headers/modsecurity；实际示例头来自 examples。该检查因假定位置不存在停止，非字节不符。初次 exit 1 的 `provenance-initial.*` 已保留；修正来源定位后重新检查通过全部 25 个已安装公共头文件。此前已通过的编译/执行/结果验证不受影响，未因此重复无关检查。

版本为 3.0.17；附录 A 归档 SHA 匹配；1455 个发布源码/头文件/解析器文件与来源一致；已安装库散列与来源构建库一致；25 个已安装公共头文件与发布来源一致。未声称另行独立重建原版。已保存原版 LICENSE、SECURITY.md；许可证/来源已核对。离线环境没有完整已知公告清单，按无网络范围未访问在线公告；**不声称已完成全面公告排查或安全准入**。未新增依赖或改锁文件，cargo audit/deny 可选且未运行。

本证据仅为参与设计团队的原版观测。**没有 Rust 修复前后执行、Rust 测试、构建、Clippy 或格式检查**；不替代独立审查、Gap 关闭或全兼容证明。未修改项目 unsafe/FFI/依赖，故此工作本身没有新增 §6.4 对象；作者应根据真实产品改动评估间接影响。永久回归、双语 §5.5 Git 记录及 Rust 配对由任务作者负责接入。

未测或更改内存 Include、普通空格残留、吞入后续声明；这些须独立跟踪。未测响应阶段、实际请求体/响应体、审计日志、持久化、链和完整官方/CRS 测试；宿主/事务消息并非完整审计或错误日志等价证明。只运行本地普通水果 pass/log 合成配置，无安全测试、策略、干预、攻击、插桩、网络流量或生产 libmodsecurity。
