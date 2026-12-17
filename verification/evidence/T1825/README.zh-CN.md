# T-1825 参与设计者：原版正常标签实测

## 身份、范围与复现
agent-4359 的参与设计证据，不是独立复验，也不是 Rust 测试。公开来源为 ADD-SP/modsec #901 评论 #7773216061（该评论实测的 Rust 集成版本 bc276b674a61fc0e181fde87e66ad4cba6900965）。本次仅调用未经修改的本地 ModSecurity v3.0.17 公开 C++ API。未编辑仓库、插桩、运行安全场景、发送流量或使用真实语料。规则仅含离线水果标签 pass/log；归档不含二进制。

在规定镜像中解压后执行 `sh run.sh`。实际共享输入是 `fixtures/cases.tsv`，第一个参数分别为六个 `fixtures/*.conf`，第二个参数均为同一 TSV。例如：

```
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t1825-native-client
/tmp/t1825-native-client fixtures/equivalent-pattern.conf fixtures/cases.tsv >out.stdout 2>out.stderr
```

原运行目录为 `/tmp/t1825-native/evidence`，初始可执行文件为 `/tmp/t1825-native/client`。构建、执行、规范化分别记录：C++ 构建成功；六次配置执行 exit0；最终断言成功。随后完整 `run.sh` 再运行成功，归档保留该次原始结果。没有 Cargo、Clippy、格式化、Miri 或 sanitizer 结果。environment.txt 仅收集版本、明确构建选项、架构、源码/库路径和哈希、已配置组件；没有环境变量全量转储。没有源码或依赖变更，也不涉及 Rust 发布龄准入。

## 来源及输入准确性
`public-comment-7773216061.md` 保留原公开评论。`published-{values,names}-pattern.conf` 精确抄录评论中的三条模式规则、ID、动作和消息。`published-*-exact.conf` 仅将选择器改为字面 X-Note，是新增对照，不冒充原已发布文件。TSV 与 `equivalent-{exact,pattern}.conf` 是依据评论同一 PATCH URI、Host、水果和时间顺序构造的**新增等价输入**，不是原归档字节。原 artifact `63ddee18-268c-4df7-8196-49de8dc6d916` 下载返回 `artifact unavailable`。因此不声称恢复了原文件。六个物理配置和同一 TSV 可原样传给 Rust 消费者。

## 公开调用及保留结果
每个配置只加载一次，按顺序执行十行 TSV，再重复一次，共二十个全新事务。每事务依次 processConnection（回环地址仅为 API 标签，无套接字）、processURI("/orchard/quince","PATCH","1.1")、添加 Host；可选先添加响应头；phase1；可选在两阶段间添加响应头；phase2；processResponseHeaders(200,"HTTP/1.1") 即 phase3。逐个添加响应头期间不执行阶段。未执行响应体或日志阶段。

所有 setup/add/phase 的原始返回整数均为1；**它不是干预/状态结果**，未调用干预 API，也不据此推断干预等价。每阶段读取公开 `tx.m_rulesMessages` 的 m_rule.m_ruleId、m_message、m_data（累计顺序），及公开 TX collection 的 resolveFirst。stdout 用十六进制无损保留消息、data、TX 字节；present 空值不同于 missing。stderr 保留原有 warning 日志。CASE 行记录原生事务 ID 到 repeat/case 的对应。规范化仅略去不确定 ID、解码 hex，保留阶段整数、累计消息及十五个 TX 键的存在性和值，不把事务合并。

## 实际结果
六配置 × 二十事务 × 三阶段 =360 快照；全部加载成功；两轮除 repeat 编号外完全一致。

* 两个已发布模式配置与新增字面对应配置的消息 ID、消息和 data 完全相同。phase1 前添加头：p1/p2/p3 累计790001/790002/790003；阶段间添加：p1 无，随后790002/790003；从不添加及最后 fresh 事务均无。空 X-Note 仍匹配 @rx .*，负例水果也匹配这个宽松操作符。名称和值集合均有效。
* 新等价控制用真实 TX 和消息观测名称、quince、lychee、空值。单头产生 quince 与 X-Note；重复头分别匹配 quince、lychee 两个明确谓词。空值产生 present-empty TX.empty_pN，与缺失不同。durian 产生 value=durian、name=X-Note，但没有 quince/lychee/empty。早期阶段可见性准确，只有 phase1 前添加时，TX.quince_p1 才在后续阶段继续保留。fresh 事务不继承 TX。
* **重要：原生的 exact/pattern 元数据并非全部相同。** 重复行 `[X-Note=quince,Content-Type=persimmon,X-Note=lychee]` 的 @rx .* 宽松值谓词：字面选择器的 TX.value_pN/logdata 是 **quince**，模式选择器是 **lychee**。提前添加在 p1/p2/p3 出现，阶段间添加在 p2/p3 出现。明确 @streq quince 与 @streq lychee 在两种配置下都匹配。这是实测正常排序差别，不可规范化掉。normalize.stdout 保留各例最终 TX。

## 断言与修正
normalize.py 检查每配置六十快照、所有返回1、两轮相同、已发布两组完全对应、已发布时间/ID、等价控制的 name/quince/lychee/empty/value/fresh TX。初版错误假设完整等价配置也完全相同，断言在重复头元数据处失败；没有改动原始观测。最终显式断言原生 quince/lychee 区别。setup-history.txt 记录该修正，不能把错误初始断言说成产品故障或根因结论。

## 来源、许可证、公告及局限
本地核对规定 tar SHA256、安装 pkg-config/运行时3.0.17、库哈希、源码 Apache-2.0 LICENSE（已复制）及 CHANGES 摘录。原公开评论已记录 GHSA-qf32-9h56-9jp3 影响 <=3.0.17、3.0.18 修复；本任务不允许网络交互，因此只注明原公开信息，没有独立在线获取或复现。规定基准3.0.17不被声称无公告问题，没有测试任何安全行为。

有限的原版正常标签实测，不是独立验证、验收、Gap 关闭或全面兼容性证明；没有测 Rust。相邻 count/@rx 声明差异仍只引用原公开评论，未测试或修改；没有声明错误矩阵结果。原生没有等价于 Rust 空 slice 的整个空集合 attach：未添加不等于观测了主机 attached-empty 区别。本次未覆盖重复附加/非法顺序、大小写变体、极端字节、状态/协议、count、phase4/5、并发、unsafe 证明或完整审计/错误日志等价。直接 TX 仅 resolve 规则创建的指定键，不是整个集合序列化。原版源码未插桩、未修改。
