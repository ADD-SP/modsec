# 请求体策略：实现与验证

本文档是 PR #137 中请求体策略支持的规范性、当前说明，并取代 PR 描述中任何过时陈述。

事务借用并保留请求字节，并公开计算后的请求体决策，包括原始及检查字节数、访问状态、超限、入站数据错误和拒绝状态。`ProcessPartial` 仅将允许范围内的借用前缀传入 phase-two 求值；事务访问器仍可读取原始请求体。禁用请求体访问时不检查字节，但引擎 On 仍执行超限 Reject：原版 v3.0.17 公共 API 证据确认 Access Off + Engine On + Reject 会产生 403 干预。零限额表示不限制；请求体恰好等于限额时不算超限。DetectionOnly 配合 Reject 会记录入站数据错误，但不会拒绝宿主请求。引擎 On 时，Reject 通过 `Outcome::RequestBodyRejected { status: 403 }` 对宿主可见。

集成测试通过实际配置加载并处理事务，覆盖访问 Off（超限时仍拒绝且检查视图为空）、DetectionOnly 加 Reject、零限额及等于/超过限额边界、partial 与 reject 结果，以及无效访问/限额/动作设置。以下检查曾在提交 `80b034866a2a706a9e6e8a3d4ea5ea8b2164b5ae` 上通过；本次修复的重测结果见 PR 更新：

```text
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

针对未修改的 ModSecurity v3.0.17 公共 API，以无害合成纯文本进行探测：限额 3 时，长度 2 和 3 的请求体 append/process 成功；Reject 模式下长度 4 产生 403 干预。未裁剪或修改的推荐配置 `/opt/modsecurity-3.0.17/modsecurity.conf-recommended`（11,379 字节）尝试加载后，在第 46 行因不支持的指令而失败。因此无法进行加载前后测量；未发送实时请求。

phase-two 规则现在可以将标量 `REQUEST_BODY` 作为目标：限额 6 且采用 `ProcessPartial` 时，前缀中包含 `needle` 会触发规则；若该字节串仅出现在前六字节之后则不会匹配。因此无需增加 URLENCODED 解析，也能观察前缀可见性。URLENCODED 参数解析、multipart/文件限额、处理器、事务控制和 force-body 明确不在范围内。没有新增依赖或 unsafe 代码。
