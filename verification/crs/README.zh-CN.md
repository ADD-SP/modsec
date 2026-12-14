
## 阶段规划的语料边界

当前离线测量见 `ASSERTION-CENSUS.md`：5,334 个阶段、2,962 个 `data` 请求体、11 个编码请求、19 个显式自动补全设置及 5 个重试断言。投影结果并未确立 Go-FTW 的运行时语义。缺失的响应、客户端、协议和状态值均为投影替代值；不支持或未观测的断言必须保持 pending。本地语料没有 `encoded_data` 或 `follow_redirect` 字段；字段缺失不代表兼容。

转换器按声明顺序为每个 FTW 阶段生成事务。输入事务的 `stage_id` 为 `<case-id>#<从零开始的阶段序号>:input`，对应输出断言的 `assertion_id` 为 `:output` 身份；checker 报告保留这两个 ID 和源顺序。观测必须带匹配的 `stage_id`；缺失、多余、顺序错乱或身份不匹配的阶段观测不能通过。对于 `retry_once`，首次尝试失败时须提供具有相同 `stage_id` 的 `retry` 事务；缺失重试证据或重试身份错误时为 pending。每项输出断言保留原始 output。该传输投影不等同于 FTW runner，也不证明 FTW 运行时兼容性。

`encoded_data` 与 `encoded_request` 按 Go 兼容的 base64 语义解码：忽略 CR 和 LF，其他无效空白及错误填充仍视为错误。完整保留解码后的字节。无效或非字符串编码字段保留在原始输入中，并将阶段投影标记为 `pending`，不会静默视为空请求体。
