# 请求体策略：实现与验证

`RuleSet::request_body_policy()` 同时提供有效数值限制及其声明来源：对应指令在已加载配置中出现时，`declared_limit` 和 `declared_no_files_limit` 为 `Some(value)`；省略时为 `None`。该区别在有序来源/包含加载中保留；重复声明采用最后一个成功解析的值。即使显式值等于默认值，结果仍为 `Some(default)`。这些字段只表示是否声明，不代表原生引擎有效默认值已等价；仅对下述已测案例作此结论。例如，普通表单标签 `fruit=pear` 在省略及显式默认值配置下，事务处理后均可读取。该元数据不改变限制执行行为。

## 延迟提供完整请求体

宿主可先创建不含请求体的事务并成功调用 `process_request_headers`，再于 `process_request_body` 前调用一次 `Transaction::set_request_body(&[u8])`。完整且不可变的切片以借用方式保留，不复制；切片必须比事务存活更久。原有 `Request::with_request_body` 仍受支持；即使 `Some(&[])` 也表示请求体已存在，不可替换。附加前仍为 `None`。在请求头处理前、第二阶段或后续阶段开始后，或发生终止处理错误后调用，均返回带类型的 `TransactionError::RequestBodyUnavailable`，且不改变请求。引擎禁用或请求头阶段提前干预仍会完成请求头处理；只有第二阶段尚未启动且无终止错误时才能附加请求体。不提供流式/分块 API，也不暗示与原生 API 身份相同。

本文档是 PR #137 中请求体策略支持的规范性、当前说明，并取代 PR 描述中任何过时陈述。

事务借用并保留请求字节，并公开计算后的请求体决策，包括原始及检查字节数、访问状态、超限、入站数据错误和拒绝状态。`ProcessPartial` 仅将允许范围内的借用前缀传入 phase-two 求值；事务访问器仍可读取原始请求体。禁用请求体访问时不检查字节，但引擎 On 仍执行超限 Reject：原版 v3.0.17 公共 API 证据确认 Access Off + Engine On + Reject 会产生 403 干预。零限额表示不限制；请求体恰好等于限额时不算超限。DetectionOnly 配合 Reject 会记录入站数据错误，但不会拒绝宿主请求。引擎 On 时，Reject 通过 `Outcome::RequestBodyRejected { status: 403 }` 对宿主可见。

集成测试通过实际配置加载并处理事务，覆盖访问 Off（超限时仍拒绝且检查视图为空）、DetectionOnly 加 Reject、零限额及等于/超过限额边界、partial 与 reject 结果，以及无效访问/限额/动作设置。以下检查曾在提交 `80b034866a2a706a9e6e8a3d4ea5ea8b2164b5ae` 上通过；本次修复的重测结果见 PR 更新：

```text
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

针对未修改的 ModSecurity v3.0.17 公共 API，以无害合成纯文本进行探测：限额 3 时，长度 2 和 3 的请求体 append/process 成功；Reject 模式下长度 4 产生 403 干预。未裁剪或修改的推荐配置 `/opt/modsecurity-3.0.17/modsecurity.conf-recommended`（11,379 字节）尝试加载后，在第 46 行因不支持的指令而失败。因此无法进行加载前后测量；未发送实时请求。

phase-two 规则现在可以将标量 `REQUEST_BODY` 作为目标：限额 6 且采用 `ProcessPartial` 时，前缀中包含 `needle` 会触发规则；若该字节串仅出现在前六字节之后则不会匹配。因此无需增加 URLENCODED 解析，也能观察前缀可见性。URLENCODED 参数解析、multipart/文件限额和处理器仍不在范围内。`ctl:forceRequestBodyVariable=on|off` 可用于 `SecAction` 和 `SecRule`。原生 v3.0.17 公共 API 证据比较 phase-1 on/off/未设置控制，以及 phase-2 的 `REQUEST_BODY` 与 `ARGS:fruit` 读取，涵盖 `text/plain`、URLENCODED 内容类型及请求体访问 On/Off。合成 `fruit=apple` 字节在所有情形下均由宿主公开访问器保留为 11 字节；访问 On 时，两种内容类型的规则均可读到 `REQUEST_BODY`，而 `ARGS:fruit` 仅在 URLENCODED 下匹配；访问 Off 时两者均不可见。控制指令未改变这些实测结果。此前的匹配/未匹配水果标签、phase-2 控制及空/缺失请求体同样未见差异，非法拼写加载失败。证据支持已测范围内的无效果实现，但不代表所有处理器/策略。原生解析器源码也仅对 on/off 构造通用 Action。精确编译和运行命令、源码与原始输出见 `verification/force-request-body-variable/`。没有新增依赖或 unsafe 代码。

## `SecRequestBodyNoFilesLimit`（当前范围）

该指令解析为非负字节数（零表示关闭此附加上限）。事务会将其应用于普通/默认正文和 `application/x-www-form-urlencoded`；有效检查/拒绝边界为两个非零值中的较小值。仅严格大于上限才算超限，等于上限可通过。请求正文动作和引擎模式沿用 `SecRequestBodyLimit` 的既有处理。本范围不把其他显式 Content-Type 当作已支持的非文件处理器：JSON、XML、多部分及文件处理均未实现。

原生 v3.0.17 源码（`src/transaction.cc` 请求正文阶段）对 URLENCODED、JSON、XML 使用缓冲正文总字节数检查该上限；多部分则使用单独计算的非文件字节数。因此原生实现不会在普通/默认正文路径应用该指令，Rust 当前范围对普通文本有意不同；多部分原生计算也未建模。原生比较使用严格 `>`，并设置 `REQBODY_ERROR`/`INBOUND_DATA_ERROR`；超限时跳过 URLENCODED/JSON/XML 解析。本引擎切片通过既有公开 API 暴露正文决策/错误及宿主拒绝，不实现原生变量或日志消息。未发送任何实时流量。

使用命令 `cargo test -p modsec --test opt_in_upstream_syntax --locked recommended_config_syntax::public_loader_reports_first_diagnostic_for_intact_recommended_config -- --ignored --nocapture` 对完整 `/opt/modsecurity-3.0.17/modsecurity.conf-recommended`（11,379 字节）直接调用公开 `Engine.load_file`。实际首条诊断为 `line 62: invalid or unsupported directive syntax`。测试校验文件字节数，不创建截断文件，也不执行 CRS 事务。

将未经修改的上游推荐配置（SHA-256：`3c48278f2746593bb98ba342cc0c9eeb0ee447829c1f74bad8756770afd8533a`）直接交给 `Engine::load_file`。本次指令支持前首次拒绝第 46 行（`SecRequestBodyNoFilesLimit`）；支持后首个拒绝推进到第 58 行（`invalid or unsupported directive syntax`）。原生 `modsec-rules-check` 接受同一文件并报告加载 7 条规则。此记录只表示进展，不代表完整推荐配置兼容。

原生 `modsec-rules-check` 配置阶段探测：在 Engine On、请求正文上限 1,048,576 时，`SecRequestBodyNoFilesLimit` 取 `0`、`1`、`131072`、`999999999` 均成功加载（规则数为零）；`Off`、`-1`、`nope` 均配置加载失败。这仅验证配置加载，不是原生事务/正文阶段对照。Rust 加载测试拒绝负数和非数字；`Off` 不作为数值接受。

## `SecParseXmlIntoArgs`（普通叶文本范围）

加载器接受 `Off`（默认）、`On` 和 `OnlyArgs`；其他值会报错。必须通过 phase-1 `ctl:requestBodyProcessor=XML` 显式选择 XML 处理器；仅设置 `Content-Type: application/xml` 不会选择处理器。处理器选定后，`On` 与 `OnlyArgs` 会按文档顺序将非空普通叶元素文本投影为名为 `xml.<元素名>` 的请求参数。重复兄弟元素保留为同名重复参数（因此 `ARGS_NAMES` 也会重复出现），不会合并。本范围不会将这些值投影至 `ARGS_POST`/`ARGS_POST_NAMES`。`Off` 不创建这些参数。`On` 保留 XML 选择器可见性；`OnlyArgs` 保留 XML 处理器标记，但 XML 选择器不返回值。无效 XML 会成为处理错误，不会被静默忽略。

定向集成测试覆盖 `<root><color>blue</color></root>`、重复兄弟水果文本、三种模式、缺省设置及无效设置、显式处理器选择，以及 XML 与 ARGS 可见性。针对该普通标签范围的原生公共 API 观察：缺省为 Off；`On` 和 `OnlyArgs` 均使用 `ARGS:xml.root.color=blue`；重复水果参数保留 apple/pear 顺序；两种模式均不投影至 ARGS_POST。OnlyArgs 保留裸 `&XML=1`，但 `&XML:/*` 和 `&XML:/root/*` 返回零；Off/On 可见文档。必须通过 phase-1 XML 处理器 ctl 选择处理器；仅 Content-Type 不会选择。原生观察到的 limit 1 分块边界行为是保留 `apple` 并设置错误标记，而 On 仍可见两个 XML 水果；limit 2 保留两者且无错误。观察基线限额为 1000；不据此声称其他正文限额默认行为。实现复用现有安全 `roxmltree` 解析器，不启用外部数据访问。

普通 XML 叶投影现在先计入已解析的查询参数，再按文档顺序仅保留剩余 `SecArgumentsLimit` 名额内的 XML 叶参数。超出部分会跳过，不会设置 Rust 正文处理错误标志。回归测试覆盖一个查询参数加 XML 叶恰好达到上限、再多一个叶、phase-2 的 `&ARGS` 计数，以及无查询参数的新事务。原生 v3.0.17 的 `Transaction::addArgument` 在接受参数前检查合并后的 `m_variableArgs` 集合；XML SAX 回调在该调用拒绝参数时停止其参数解析器。此处记录的是源码层面的对应关系；尚未对这些完全相同的夹具完成独立原生运行时对照。

## 分块追加作用域

需要追加时应用普通大小限制并保留此前前缀时，应使用新的[分块追加 API](request-body-append.zh-CN.md)，而非暂存。本节在已记录的普通字节范围内取代前文旧的“无分块 API”描述；处理器解析仍延迟进行，现有整体请求体 API 不变。
