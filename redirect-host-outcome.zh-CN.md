# 宿主重定向观察

`Outcome::Redirect { status, rule_id, path }` 将匹配到的 SecLang `redirect` 动作作为宿主观察结果返回。它不是拒绝；引擎不会构造响应、跟随路径或执行网络 I/O。本范围仅接受字面的源站相对路径（例如 `/fruit/pear`）；加载时拒绝绝对地址和 scheme-relative 地址。状态码默认为 302，`status` 动作可指定状态码，且与两者的文本顺序无关。

宿主仍负责决定是否以及如何应用此观察结果。

安装观察器时，`Observer::on_redirect` 会收到 `RedirectObservation`，其中包含事务令牌、阶段、源规则 `rule_id`、选定状态码，以及仅在同步回调期间借用的路径。仅当 `SecRuleEngine On` 下匹配的重定向实际生效时才发出此事件；DetectionOnly 和 Off 模式不会请求干预。现有 `on_rule` 回调保持兼容，仍报告规则与状态码关联。

## Rust 参考回归重放

Rust 适配器按顺序保留阶段结果，并将重定向记录为类型化的 `result=redirect`、数值型 `status` 和 `rule_id`，以及 `path_utf8_hex`。路径以精确 UTF-8 字节保存，与状态码和规则身份分离；适配器不会跟随路径。范围仅限隔离合成回归生产器中的普通字面量 `/fruit/...` 路径。缺失阶段不等于 `continue`，输入中提供的响应状态也不是推断出的干预结果。此观察增强证据细节，但不会自动使 fixture 断言通过：没有经过验证的映射时，批处理报告仍将断言标记为未评估。既有结果变体仍可用；此扩展不代表完整回归兼容性。
