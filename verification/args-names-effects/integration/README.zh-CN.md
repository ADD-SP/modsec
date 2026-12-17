# 主线集成（2026-12-17）

本目录是作者侧普通功能证据，不是独立审查或 Safety。生产端点为
`1714e464f7aa3cd5fa71c39fa6eb080cb8cdb6e7`；后续提取夹具和记录不改生产代码。

Swarm merge_base 将主线 `76393a0230293fe77e7ef957a8cccc8869681551`
合入已发布的 `af3405065042dc90e98333add83c44ad089d9afa`。共同祖先是
`304e45ae56d2618214b053646a379a0309986ba7`。仅 evaluate.rs 冲突；主线缩进变化
扩大了两个冲突块。将 stage1→stage2 的精确差异（75 行新增、无删除）以
`git apply --ignore-space-change --reject` 应用于 stage3，四块全部成功，随后
nightly 格式化。没有手搬无关主线改动。合并检查点
`461518d013d84e3d1c7a30e120d23b49d7915bdb` 保留两个原端点为父提交。

随后用 BTreeMap 按 ASCII 折叠的成员字节索引分组，供保留单数上下文和 TX
重放共用。保持组首次出现顺序、每个物理索引、原拼写和组内顺序，避免对不同名称
的二次扫描；复杂度为 O(n log n) 次字节键比较、O(B+n) 存储。无外部输入
unwrap/expect、unsafe 或依赖变动。原安全集合策略模型及 GNU 常量、支持位宽、
净室来源不变，见 collection-order-model.md，不声称通用 STL 一致性。

英文版给出完整可复现命令。两客户端加载同一物理 fruit.conf；依次执行两个相同
正例和一个全新负例。组合大小写交错裸名称、混合查询/方法、整个 TX、链首
multiMatch、保留消息槽和第二阶段 TX/logdata 见证。后两种仅检查既有消费者
共存，不扩大裸名称修复的链/multiMatch 范围。永久 Rust 测试还断言 TX 值和
隔离。无 intervention 调用、插桩或外部流量。

结果：28 行有序标准输出逐字节相同，无规范化；是累计阶段快照，不是独立事件
计数。原版返回 1 和 Rust Continue 映射为 continue=1。规则 ID、消息和 logdata
（包括两个链首槽）一致。原版 stderr 保留原诊断时间/ID，不与 Rust 构建 stderr
比较。不声称完整错误/审计日志或任意输入一致性。原 §5.5 证据、回归和端点不变。
最初直接 rustc 链接因继承的非标准产物布局失败，改 Cargo 示例后成功，没有功能
测试失败。

原版为未修改的 Linux ModSecurity 3.0.17；归档 SHA-256 为
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50。
g++ Debian 14.2.0-19，rustc 1.100.1 (20ddd0171)，cargo 1.100.1 (3acc79c0c)。

§6.4：无直接新增或修改 unsafe，已删除的头部 CXX 桥仍不存在。src 的自写
unsafe 仅 detector.rs。候选/顺序改变间接影响 detect_sqli、detect_xss 及
modsec_detect_sqli、modsec_detect_xss（均在 modsec::detector）；四项都须当前
完整 head 的独立报告，不能因契约未变排除。无 unsafe impl。包装生命周期/存储
契约未变，但可达输入和次序变化仍须 Safety；已通知 Driver，本证据不替代。

干净检出锁定构建、正常/边界/错误回归、nightly 格式化和全目标 Clippy 在 PR 分别
记录版本和原始输出。范围不涵盖完整兼容、所有调度、原生故障；未执行未经授权的
安全/对抗测试或直接 unsafe 调用。
