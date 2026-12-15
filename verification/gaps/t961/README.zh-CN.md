# T-961 原生实测（参与设计者，不是独立复验）

## 来源与范围
2026-12-15 UTC 在隔离临时容器中使用预装 /opt/modsecurity-3.0.17
及 /usr/local 公开 C++ API。未改上游源码或项目仓库。
仅使用本地合成水果标签规则和事务对象；无网络流量、插桩、安全测试、
极端数值或第三方产物。

来源为 ADD-SP/modsec PR #526 评论 7740141499、7740231807。
后者代码块实际为 985 字节：fruit= quince 多一个空格。删除该空格得到
original.rules，恰为 984 字节，SHA-256：
8a8b5ba6f79878856aafe4171a4c375cd63fcd0edbee688ada552e7afff9e7b7。
transcribed.rules 原样保留 985 字节，SHA-256：
c97782b81ead72e44b939de587c14e0a9c09cfe60611a232167a7a0109b819dd。
两份实测结果相同。

官方压缩包摘要符合附录 A；src/、headers/ 中归档的 487 个
.cc/.h/.hh/.ll/.yy 文件与预装构建树逐字节比较，无缺失或差异。
安装库与构建树库摘要相同（见 provenance.txt）。并非重新构建，
也不保证所有生成文件或第三方文件。运行时及 pkg-config 均显示 3.0.17。
environment.txt 保存编译器、动态依赖、环境变量；upstream-config.log
保存原始配置及功能检测。没有生产依赖或 Rust crate 变更。
已检查 Apache-2.0 许可证与 SECURITY 政策，并通过官方随附 CHANGES
检查已公布公告，其相关版本摘录保存于 provenance.txt；
不声称在线公告最新或全面无漏洞。

## 复现
在 kon-modsec:swarm-v2 中解压至 /tmp/t961-native。
每个 .rules 文件就是完整配置，无 Include、SecDefaultAction、
请求头或请求体。命令：
```sh
cd /tmp/t961-native
g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native
./native original.rules
./native transcribed.rules
./native minimal.rules
./native nonmatch.rules
for f in stored-*.rules numeric-*.rules nonnumeric-*.rules operand-*.rules same-phase.rules repeated-assignment.rules; do ./native "$f"; done
```
每次进程加载一次规则，依次创建 GET /fruit、POST /fruit、PUT /fruit、
HEAD /typed、DELETE /negative-control 五个独立事务。
依次调用 processConnection（回环地址）、processURI(uri, method, "1.1")、
processRequestHeaders、processRequestBody、intervention。
这些 API 参数不会建立网络连接。程序记录各调用返回值、最终干预及状态、
通过 rule_message.h 读取公开 tx.m_rulesMessages
（m_rule.m_ruleId、m_message、m_data）。不读取 TX 内部值。
无非确定数据规范化；对应 .out 保留原始输出。
最初编译发现干预结构需 modsecurity:: 命名空间限定，最终源码已修正并编译通过。

## 结果
所有事务调用返回 1。原文件与转录均加载 12 条规则，无解析错误。
GET、POST 无干预、无消息；PUT 状态453，消息94823:decimal-prefix:；
HEAD 状态454，消息94833:typed-control:；DELETE 无干预、无消息。
这是重新测量原生结果；公开 Rust 输出不是本次新实测，Rust 由作者负责。

minimal.rules 加载3条规则：fruit=12pear；仅 PUT 执行 fruit=+2；
第二阶段 @streq14 匹配则拒绝453、消息94823 decimal-prefix。
仅 PUT 匹配。nonmatch.rules 只将预期改为15，五个事务均不匹配、
无干预和消息。

其余控制均只有 PUT 匹配、拒绝453、消息94823，data 为空：
|文件名主体|已存值|操作数|后续精确匹配值|
|---|---|---|---|
|stored-prefix-plus|12pear|+2|14|
|stored-prefix-minus|12pear|-2|10|
|stored-prefix-macro-plus|12pear|+%{TX.step}, step=2|14|
|stored-prefix-macro-minus|12pear|-%{TX.step}, step=2|10|
|numeric-plus|5|+2|7|
|numeric-minus|5|-2|3|
|nonnumeric-plus|plum|+2|2|
|nonnumeric-minus|plum|-2|-2|
|operand-prefix|12pear|+2pears|14|
|operand-nonnumeric|12pear|+pears|12|

same-phase.rules 仅将最后匹配移至第一阶段，结果仍仅 PUT 匹配且状态、
消息相同。repeated-assignment.rules 在 fruit=12pear 之前增加无条件
fruit=quince、fruit=plum，加载5条，结果仍仅 PUT 匹配且状态、消息相同。
故缩减的已存前缀值行为不依赖阶段转换或先前重复赋值；
但解释原始 GET/POST 不匹配时不能忽略那些后续无条件赋值。

## 局限
只证明这些普通有限夹具的公开加载结果、阶段返回值、干预及保留消息。
精确匹配间接观察最终字符串，并非观察内部数值类型或执行顺序。
不据此宣称实现内部根因。未覆盖广泛语法、成员名、错误路径、响应、
持久化、日志输出/审计、并发或完整兼容性。属于作者侧设计协助，
不是独立验收证据。
