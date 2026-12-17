# 最新主线实际集成（2026-12-17）

这是作者侧有限普通功能检查，不是独立审查或 Safety。Swarm merge_base 将实际主线
`e9ec6c860894045d3c6b35faa2c56e82604de12c` 合入 PR 原 head
`07f66e891fedcf883b9438284e8ec2a9dde4b9ce`，产生生产检查点
`5482efbc51a889726a2ca1fa6da8cf18e337f2f6`。共同祖先为
`cf2d72fee038c890248eb7a83ab5e509c3816959`。文本冲突块为零，无手动搬运无关改动。
三方差异核对包括主线标量 URI 链首提交、整个 TX 保留元数据、Unicode 回退、
setvar 解析和宿主调试观察。PR 是 A2 安全 Rust 集合顺序及裸名称分组重放；
文本干净不代表共享消费者语义已证明正确。本增量生产变化仅为实际主线合并，
A2 的 GNU 常量、位宽回退、净室来源和复杂度不变，见 collection-order-model.md。
没有复制 GPL/GCC 实现或表数组。

英文版列出完整可复现命令。combined.conf 在原果标签夹具上增加标量 URI
multiMatch 链首及后续 TX 见证。原 integration 下两个源码客户端加载同一物理文件，
运行两个相同正例，再运行全新关闭子规则门的查询，记录第一、二阶段累计消息。
合并生产检查点两端标准输出 40 行逐字节一致，无规范化。覆盖重复和大小写的裸名称
动作轨迹、混合方法/查询、整个 TX、具名及标量 URI 链首消息槽、保留 logdata 和
后续状态。关闭门仍保留一次链首成功但无子动作。永久测试仍归入 request_fields。
这不是整个 TX、任意链、日志序列化或所有输入一致性的结论。

完整读取 #1201 的七条公开讨论。public-comment.txt 保留 #7817296270；
public-7817296270.conf 与该评论 apache 围栏字节一致，SHA-256 为
`ec30c543cac94a8c30e4435ab5d2702b543bbb667c18a5a65b71e9aec7d1fc30`。
按公开说明用全新 POST/GET/POST /fruit，无请求头或正文；客户端额外记录第二阶段，
原差异在第一阶段即出现。不声称恢复任何历史私有文件字节。同一生产检查点 Rust
POST 仅产生 249612 TX:plum|guava；原版产生 249612 TX:mango|kiwi 和
249613 TX:echo|kiwi；GET 两端均无消息。保留双方原始输出与 stderr，不能算通过。
T-2507 / #1206（agent-5960）单独负责修复，已直接协调，本增量不竞争修改整个 TX。
该证据补充 §5.5 T2492-001，不得声称主线合并已修复。已有四个 whole_tx 回归通过。
后续与 #1206 集成仍需重新评估影响。

environment.txt 记录版本、归档摘要和生产端点。仅用未修改附录 A 3.0.17、
现场编译源码客户端和公开安全接口，普通合成果标签 pass/log 数据。没有插桩、
intervention 调用、套件、外部流量、raw/unsafe 或安全测试。原版 stderr 保留原时间
和标识，不声称完整错误/审计日志一致性。构建、测试、格式、Clippy 在 PR 分别记账。

§6.4 重算：没有直接新增/修改 unsafe；移除的 CXX 头桥未恢复。项目 Rust 源码
unsafe 仍仅在 detector.rs。间接受影响对象为 modsec::detector 下 detect_sqli、
detect_xss、modsec_detect_sqli、modsec_detect_xss 四项。共享 A2 顺序可达选择器
分派，不能因其契约和指针生命周期不变而排除。没有 unsafe impl，也未发现主线
安全的链首、TX、回退或调试改动引入其他 unsafe 对象。已通知 Driver：新完整 head
逐项独立 Safety 仍是门禁；普通功能检查及历史报告不能替代。
