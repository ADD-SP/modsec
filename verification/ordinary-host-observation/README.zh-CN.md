# 普通宿主观察

本例通过公开 API 展示已有的宿主警告交付，不修改引擎。在干净检出及镜像提供的
v3.0.17 环境运行：

```sh
verification/ordinary-host-observation/run.sh /tmp/fruit-observation
cargo test -p modsec --test message_logging --locked ordinary_host_observation
```

脚本使用 `g++ -std=c++17 -Wall -Wextra -Werror` 和
`pkg-config --cflags --libs modsecurity` 编译原版客户端，并以锁定依赖运行 Rust
示例。原始输出存放在检出目录之外。不发送网络流量，连接地址只是内存 API 参数。
两端均只加载一次相同的 `fruit.conf`，依次处理 `/apple` 的独立 GET、POST、GET 事务。

## 公开观察路径和结果

原版通过 `setServerLogCb` 和 `RuleMessageLogProperty` 注册回调，在回调中复制借用
消息，处理后独立读取 `m_rulesMessages`。`RuleMessage::getPhase()` 返回规则阶段，
指针相等检查消息属于当前事务。Rust 实现 `Observer::on_log_delivery`，通过
`Rules::with_phase_observer` 附加观察器，在返回前复制事务标记、阶段、规则 ID 和
出现序号。将 `Transaction::messages()` 与 `message_contexts()` 配对读取阶段与
事务关联，并独立读取 `retained_messages()` 获取原版兼容保留记录。事务标记仅在
进程内有效，不能跨引擎比较数值。`on_message` 是保留记录观察，不代替警告交付。

每个 GET 两端均按顺序交付并保留 **248601/阶段1、248603/阶段2、248605/阶段5**，
消息为 `apple`。nolog 规则 248602、248604、248606 不出现在任一通道。POST 两个
通道均为空。原版阶段返回1，无干预（状态字段200）；Rust 返回 Continue。相同水果
标签要求按 ID/阶段关联而不能按文本识别。原始输出见 `evidence/`；不声称序列化或
文本完全一致。这里 `Some("apple")` 与 `"apple"` 表示相同消息；事务指针/标记在
各自客户端内部核对，不合并成一个 ID。

这是作者的有限实测，不代替独立复验，也不证明完整 CRS 兼容。审计引擎关闭；不涵盖
审计输出、阻断、链、阶段3/4、任意标志或官方测试集。没有插桩、生产 FFI/unsafe
变更、依赖变更，亦无直接或间接受影响的 §6.4 对象。原版客户端仅使用安装的公开
C++ 接口，不链接到 Rust。§5.5 可追溯记录见
[调查记录](../gaps/HOST-ORDINARY-CALLBACK-2486.md)。
