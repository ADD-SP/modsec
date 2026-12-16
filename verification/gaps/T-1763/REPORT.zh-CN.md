# T-1763 参与设计者原生实测

这是参与设计/作者侧证据，不是独立复验。已重读 #864 评论 7767166715 和 #881 评论 7767467273。仅测残留第 3 项的普通非链 SecRule 主规则；后续 SecAction 只是原公开夹具的读回见证。未经修改的本地公共 C++ API 和 pkg-config 均为 v3.0.17。只用离线合成果名 pass/log 规则；没有网络流量、安全测试、干预调用、源码改动或插桩。

解压至 `/tmp`，执行 `bash /tmp/T-1763-native/reproduce.sh`。源为 native.cpp，输入为 fixtures/*.conf 和 inputs.tsv，原始输出 raw/，重放输出 raw-replay/。配对必须让原生及 Rust 消费同一组解压后的物理文件；不要为两端分别重新生成。作者需保留 Rust 源及修复前后输出。本报告只陈述本人原生实测，不推断 Rust 结果。

每配置加载一次，依次四个全新事务：PATCH+kumquat、PATCH+medlar、PATCH 无 X-Fruit、GET+kumquat。URI /orchard，HTTP/1.1，loopback 127.0.0.1:18740→127.0.0.1:80，Host orchard.local；响应 200、Content-Type text/plain、无正文。processURI 顺序为 URI、方法、版本。请求头/体、响应头/体、logging 各调用一次。保留原默认正文访问配置，不据此声称正文规则已求值。

读取公共 m_rulesMessages 的规则 ID/消息/数据/阶段；另行真实捕获公共结构化 server-log callback；直接 resolveFirst 在初始、phase1、phase3、结束区分 TX 缺失及存在空值。文本无损 hex；回调与保留记录各自保序，不声称跨通道时序。

18 配置全部接受，72 个事务，360 次阶段调用均返回 1，退出码全为 0，运行 stderr 均为空。保留记录及实际回调各 244 条，每事务两通道完整有序投影相同。summary.tsv 为直接 copy 读回，raw 保留所有原始结果。

两种小写别名 RULE:logdata / RULE.logdata 实测相同：
- exact-public 精确保留公开 kumquat 头条件、缺失 TX.absent 声明及复制。命中 copy **存在但为空**，主 917419 的 kumquat 空数据、phase1 917420 tamarillo 空数据、phase3 917421 salak 空数据均保留并实际回调，917422 soursop 存在性见证触发。medlar/缺头不命中，copy 缺失，主及存在性见证不触发；无条件后续读回仍输出空。GET kumquat 也命中头规则。
- missing 添加前后动作：命中 before=plum、copy 存在空、after=rambutan；不命中均缺失，后续阶段继续。
- empty 前置普通 PATCH 规则以缺失 TX 展开创建 fruit 存在空；命中 copy 存在空。直接读回 fruit 区分存在空和缺失；新 GET 无泄漏。
- present 前置 PATCH 设置 fruit=medlar；命中 copy 和主/后续数据为 medlar。GET kumquat 不执行初始化，copy 存在空。
- surround-missing 命中数据 salaktamarillo；surround-present 的 PATCH kumquat 为 salakmedlartamarillo，GET kumquat 为 salaktamarillo。
- ordered 主规则先 fruit=pear，再复制声明 %{TX.fruit}，最后 after=rambutan。copy 与主/后续数据实为 pear，after 为 rambutan；不命中这些值均缺失。仅记录动作效果，不建议改动作顺序。
- method-missing 用普通 REQUEST_METHOD PATCH 条件，三个 PATCH 均产生 copy 存在空，GET 不命中且 copy 缺失，独立确认 processURI 参数顺序。

大小写另列：case-control 的 RULE:LOGDATA/RULE.LOGDATA 在 fruit=medlar 时，主数据仍为 medlar，但 copy 存在空、后续数据空。不要据此扩大修复为通用大小写折叠。

provenance.txt 仅记录允许的版本、构建选项、组件宏、路径、链接及哈希。附录 A tar 校验吻合，库哈希已保留。已读本地 Apache-2.0 LICENSE、SECURITY.md 及 CHANGES 的公开 GHSA/CVE 标识，仅作本地来源元数据核查；不是全面新鲜公告审计、依赖准入或生产安全认可，未研究/测试安全问题。没有 Rust 依赖变更，audit/deny 可选未运行，没有环境/缓存/凭据转储。

原生 warnings-denied 编译通过。首次错误地把公共枚举写成类成员导致编译失败，已改为命名空间限定后成功并执行全部用例。首次 tar 参数位置错误，最终归档已纠正且不含二进制。本人未运行 Rust 构建/测试/Clippy/fmt；无官方/CRS/随机/性能/审计输出检查；不声称修改或验证通用缺失策略、严格 MATCHED_VAR、未知/畸形输入、扩展注册、默认日志或嵌套。Rust 实际变更的 §6.4 调用者影响须由作者评估。
