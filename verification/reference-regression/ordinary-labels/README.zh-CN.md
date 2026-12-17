
### 增量干预配对

命名配对使用独立的 `paired-intervention.rules`：保留原 ID 6501 pass/log 规则，并在相同 POST 方法匹配上增加 ID 6502 deny/status:418。因此原有普通 pass/log 消费者及夹具保持不变；全新 GET 仍是无干预控制。两个公开 API 客户端均报告宿主可见的干预及状态码：Rust 来源于返回的 `Outcome::Deny`，原生侧来源于 `Transaction::intervention()`。状态码缺失表示不可用，与实测 `continue` 且无干预不同。运行上文相同的命名配对命令；输出解析分别保留断言、观测和原始流。KAT 要求 POST 状态为 418、GET 无状态码；定向消费者测试覆盖状态不匹配、数据缺失、预期状态错误及阶段观测交换。

**负返回值限制：** 此普通水果合成请求不能如实产生原生生命周期 API 的负返回值。已安装的公开 v3.0.17 中，`pkg-config --modversion modsecurity` 为 `3.0.17`，头文件 `MODSECURITY_VERSION_NUM` 为 `30170100`。`/opt/modsecurity-3.0.17/src/transaction.cc` 中本 KAT 调用的实现分别在第 250 行（`processConnection`）、第 443 行（`processURI`）、第 466/471 行（`processRequestHeaders`）返回字面值 `true`，第 597 行（`addRequestHeader`）返回字面值 `1`；实际原生 KAT 的七次调用也都观测到 `1`。负值需要失败条件，不属于普通良性请求；故意诱发失败超出本 KAT 范围。因此既有预期不匹配 KAT 仅表示断言不匹配，绝非负调用返回证据。未来若为部分失败增加解析器/报告覆盖，应使用明确标记的合成 ledger：先记录实际调用前缀，再记录负返回，且其后无调用；该记录必须与原生运行时观测分开。本任务不声称观测到了原生负返回。

Rust 客户端现会在每次实际调用 `process_request_headers()` 后立即输出一条 `CALL`。其 `result` 是该调用真实返回的 Rust `Result<Outcome, Error>` Debug 值（例如 `Ok(Deny { status: 418, rule_id: 6502 })` 或 `Ok(Continue)`），并非虚构的原生整数。两端的 `api_calls` 均保留原始 stdout 位置、事务和阶段身份、结果类型及明确的可用性。实时 named-pair 调用必须包含实际调用记录；缺失记录或任何格式错误的 `CALL ` 行均使该次运行不可用。历史上其他格式有效但无调用证据的记录仍可解析，并明确报告 `api_calls_availability=unavailable` 及空列表；绝不依据预定阶段推断调用。`source_index` 是过滤协议行之前原始 stdout 的从零计数行位置。公开 producer KAT 会投影 Rust 调用证据及原生调用记录，原有阶段断言仍独立保存。Rust 错误以输出的类型化结果文本保留；调用级错误仍使配对结果不可用，绝不算通过。

普通内存 `ClientObservation.stage_record` 还会将类型化 KAT 观测中实际测得的 POST 阶段 `message`、`logdata` 和有序 `tags` 写入 `actual.stages`。它们来自实际观测行，而非声明或预期断言。空字符串及重复标签均保留。GET 同级阶段没有这些测量，因此不会伪造值。报告会投影这些字段。除显式绑定外，不重建引擎阶段或配对身份。

### 显式提供观测的报告设计

严格固定报告在每个配对位置增加 `phase_observations`：分别显示实测 native 整数返回值和 Rust `Result` 调试值及其可用性。两者 API 契约不同（native 整数表示调用完成情况；Rust 类型结果表示继续、干预或错误），因此不作相等判定。缺失值明确不可用，绝不从消息数、预期断言、干预或 HTTP 状态推断。现有原始凭证、来源/版本/顺序/摘要校验仍是前置条件。这仅是固定客户端报告，不构成一般语义对齐或兼容性证据。

命名协议输出选中消息的 ID 与标签，并不输出完整有序消息账本。
`rule_id` 比较该实际选中身份（消息数为正且 ID 非零时；零也用作生产者占位值）。
不得从夹具、预期结果或其他事务推导 ID。两个类型化事务记录的
`retained_messages` 默认不可用；仅真正测得完整有序记录的调用方可提供此可选字段。
合成 KAT 显式提供记录，包括实测为空的 GET 账本。仅消息数为零不能生成账本或标签。

批量适配器同样仅保留显式提供的可选标签、消息与可用性标记；普通 native 输出中
不存在的字段仍不可用。缺失、null、畸形及显式不可用字段不能计为实测相等。
合法空数组、空字符串仍为值；顺序、重复项与实测规则 ID 均参与比较。
汇总仅按 `equal`/`different` 计数，与预期断言及凭证准入独立。
这些合成阶段报告不代表完整运行时准入、兼容性、套件覆盖或引擎/native 执行。

普通类型化标签报告保留 fresh GET 的实测 `messages=0`、结果和宿主效果，但该事务没有选中消息的标签或 ID。这不代表观察到了空消息账本：旧客户端协议没有提供完整账本。合成完整报告 KAT 单独证明显式测得的 `messages: []` 可比较，而缺失、null、格式错误或标记不可用的通道不可比较。完整合成消息记录中的规则 ID 作为实测关联数据比较，绝不以预期 ID 替代。若完整记录缺少实测 `rule_id`，关联不可用，即使其他标签相同也不得计为相等。有序重复项仍有意义。覆盖计数仅计实测相同或不同字段。

### Rust 客户端自测

永久单元测试覆盖有序 GET/POST/GET/GET 观测、字节 URI 与重复请求头、畸形规则及不支持选项。测试断言文件和加载错误确为错误，而有效未匹配则成功返回 `Continue` 且无消息。从工作区根目录运行：`cargo test --locked -p ordinary-labels-rust`、`cargo clippy --locked -p ordinary-labels-rust --all-targets -- -D warnings`、`cargo +nightly fmt --all -- --check` 和 `cargo llvm-cov -p ordinary-labels-rust --locked --json`。覆盖率仅限此 package，不排除任何文件。这是合成客户端自测覆盖，不代表套件覆盖或引擎兼容性结论。
