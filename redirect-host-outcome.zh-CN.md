# 宿主重定向观察

`Outcome::Redirect { status, rule_id, path }` 将匹配到的 SecLang `redirect` 动作作为宿主观察结果返回。它不是拒绝；引擎不会构造响应、跟随路径或执行网络 I/O。本范围仅接受字面的源站相对路径（例如 `/fruit/pear`）；加载时拒绝绝对地址和 scheme-relative 地址。状态码默认为 302，`status` 动作可指定状态码，且与两者的文本顺序无关。

宿主仍负责决定是否以及如何应用此观察结果。

安装观察器时，`Observer::on_redirect` 会收到 `RedirectObservation`，其中包含事务令牌、阶段、源规则 `rule_id`、选定状态码，以及仅在同步回调期间借用的路径。仅当 `SecRuleEngine On` 下匹配的重定向实际生效时才发出此事件；DetectionOnly 和 Off 模式不会请求干预。现有 `on_rule` 回调保持兼容，仍报告规则与状态码关联。
