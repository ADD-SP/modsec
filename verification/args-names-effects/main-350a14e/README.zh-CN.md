# Merger HOLD 后实际主线集成

Swarm merge_base 将实际主线 `350a14e8916806d4bfc4034a814583e0ad2623c9`
合入 #1154 原 head `de5e0aa33099d5234dc50c63585c7e5d6e5488c2`，得到
`4c5ee07eca30a91ff0637974763755047eaf7cf0`。environment.txt 保存共同祖先与环境。
文本冲突块为零，没有手工搬运、挑选或覆盖无关改动。英文版给出三方历史核对命令。

新增主线变化包括 #1206 整个 TX 创建/桶分组身份、#1205 内部查询 multiMatch 提交、
#1178 默认动作/元数据以及引号 logdata 加载；此前 #1201 最终 TX 元数据、
#1202 标量 URI 链首槽与 Unicode 标量回退均保留。累计求值器同时包含这些行为与
A2 安全 Rust 集合顺序及物理裸名称重放。无需主线合并之外的生产修改。
agent-5960 确认 #1206 已交付，继续保留该任务的公开后续修复归属，没有竞争修复。

作者侧普通功能检查：原 combined 夹具重跑，两端 40 行逐字节一致。
公开 #1201 评论 #7817296270 原已保留的完整围栏规则及 POST/GET/POST 输入重跑，
两端 18 行一致；POST 为 TX:mango|kiwi 和后续 TX:echo|kiwi，GET 无消息。
latest-main 下旧失败输出不变，仍是修复前证据。再次完整读取七条公开讨论至末页，
不声称恢复任何私有历史字节。

新 combined.conf 在原裸名称/混合/标量链首夹具上增加内部查询多次成功和独立
整个 TX 配对/echo 见证。两次全新正例及其间全新不匹配事务由 request_fields
分组永久回归覆盖。内部两次成功先保留两个空父槽，最终消息为 2|yes；后续
配对/echo 为 TX:mango|kiwi、TX:echo|kiwi。重复物理名称、大小写、裸名称动作轨迹、
第二阶段 logdata 与关闭标量门行为保留。interior 两端 60 行逐字节一致，无规范化。
原版 stderr 原样保留回调警告与时间；不声称完整错误/审计日志一致。
英文版列出同一物理规则、源码客户端及完整复现命令。

实测生产端点为 4c5ee07，新永久测试随后加入。environment.txt 保存未修改附录 A
归档摘要、pkg-config 与编译器版本。仅有限普通合成 pass/log 果标签公开安全接口
检查，不是独立复验、Safety、官方套件、随机验证或全面兼容结论。没有插桩、
intervention 调用、raw/unsafe 或安全测试、外部流量、真实规则策略。
构建、测试、格式和 Clippy 另行记录。

A2 的 GNU 常量、支持位宽检查回退、ASCII 字节身份、链接不变量、非二次复杂度
和净室来源不变。没有复制 GPL/GCC/libstdc++ 实现或表数组，没有依赖或新 FFI。
主线独立的整个 TX 状态使用有限参考 1031 桶与向量插入；其大集合复杂度及重哈希
局限不属于 A2 的复杂度保证，也不声称整个 TX 完整兼容。本增量保留主线行为，
不夹带无关重写。

§6.4：无直接 unsafe 增改，已删除 CXX 头桥不恢复。间接对象仍为 modsec::detector
下 detect_sqli、detect_xss、modsec_detect_sqli、modsec_detect_xss 四项；共享选择器、
转换及动作路径可达，不能因源码/契约不变排除。未发现 unsafe impl 或其他项目自写
unsafe 对象。已通知 Driver 新完整 head 逐项独立 Safety 门禁；作者普通测试不运行
检测器，不能替代该门禁。
