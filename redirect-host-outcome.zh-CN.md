# 宿主重定向观察

`Outcome::Redirect { status, rule_id, path }` 将匹配到的 SecLang `redirect` 动作作为宿主观察结果返回。它不是拒绝；引擎不会构造响应、跟随路径或执行网络 I/O。目标仅作为不透明宿主数据：接受绝对地址、scheme-relative 地址和相对字符串，不解析或访问目标。普通 redirect 参数展开受支持的事务宏，缺失值为空。历史字段名 `path` 也承载绝对地址；空参数仍为加载错误。状态码默认为 302，`status` 动作可指定状态码，且与两者的文本顺序无关。

宿主仍负责决定是否以及如何应用此观察结果。

安装观察器时，`Observer::on_redirect` 会收到 `RedirectObservation`，其中包含事务令牌、阶段、源规则 `rule_id`、选定状态码，以及仅在同步回调期间借用的路径。仅当 `SecRuleEngine On` 下匹配的重定向实际生效时才发出此事件；DetectionOnly 和 Off 模式不会请求干预。现有 `on_rule` 回调保持兼容，仍报告规则与状态码关联。

## Rust 参考回归重放

Rust 适配器按顺序保留阶段结果，并将重定向记录为类型化的 `result=redirect`、数值型 `status` 和 `rule_id`，以及 `path_utf8_hex`。路径以精确 UTF-8 字节保存，与状态码和规则身份分离；适配器不会跟随路径。范围包含已准入的普通 redirect 目标，不访问任何 URL。缺失阶段不等于 `continue`，输入中提供的响应状态也不是推断出的干预结果。此观察增强证据细节，但不会自动使 fixture 断言通过：没有经过验证的映射时，批处理报告仍将断言标记为未评估。既有结果变体仍可用；此扩展不代表完整回归兼容性。

## Redirect/drop 准入后续（T2840）

普通 `SecRule` 和 `SecAction` 接受 `drop`，其行为为类似 deny 的干预，
不是关闭套接字请求：宿主收到 `Outcome::Deny`。状态码 200 回退至 403。
最后一个显式破坏性动作选择 deny/drop、pass、allow 或 redirect。
Redirect 选择 301–307，否则回退至 302（包括继承的状态码）。本引擎有限范围内
不支持的宏名称仍明确加载失败。响应构造和目标策略由宿主负责。

永久测试集中在 `message_logging::redirect_host_outcome`：
`cargo test -p modsec --test message_logging redirect_host_outcome --locked`。
作者成对证据和局限见 `verification/host-redirect-drop/README.md`。
不声称完整原生 debug/error/audit 及破坏性消息元数据等价。
Gap 保持开放，等待独立审查和复验。

## 加载时更新的重定向

动作更新另行接受非空字面目标（包括绝对 URL），以及 `REQUEST_METHOD`、
`REQUEST_URI` 和具名 `REQUEST_HEADERS` 值的宏。目标仍只是惰性的宿主元数据，
不会获取 URL。其他宏族和字面控制字节在加载时拒绝；展开后非 UTF-8 的目标
返回强类型执行错误。此有界宏集合避免改变相对于声明中可变动作的展开时机。
显式声明的状态码会保留，即使超出普通重定向的 301–307 规范化范围；否则
保留 301–307 的阶段默认状态码，无此默认值时使用 302。
此更新路径与普通 redirect/drop 准入分开。证据及消息/适配器限制见
`verification/gaps/evidence/T2839/REPORT.md`。
