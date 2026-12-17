# 原生参考回归适配器

`receipt_admission.py` 是声明位置与唯一 native/Rust 行之间唯一的类型化内存准入边界。它保留文件/用例位置、出现次数、类型化身份和声明字段（包括未知值），并拒绝错误的序号约定、重复身份、缺失/重复行、错误类型及缺少声明范围。收据只建立身份关联，不证明已派发、已执行或已证明。配对比较仍必须通过现有 producer 来源、源摘要、运行时和范围校验。KAT 仅使用合成水果标签，不运行 producer 或引擎。

嵌套 JSON 对象与数组以不同的不可变类型快照保留（包括对象顺序、数组顺序、空容器、重复记录及不同标量类型）；遇到非 JSON Python 值会拒绝，而非字符串化或静默转换。此修复仅针对准入边界的内部有损表示，不改变声明计数或断言策略，也不使既有 producer 测量失效。永久合成 KAT 覆盖准入后变异及类型化读回。

运行器另输出有序 `phase_calls`，依次记录请求头、请求体、响应头、响应体和
日志阶段。`called` 表示确实调用了原生 API；未调用的请求体显式记为
`omitted`，绝不合成为 Continue。仅对返回整数的 API 保存返回值。
`processLogging` 是 void：实际调用已记录，但返回值明确标为不可用；日志回调
仍作为独立原始证据保留。干预 URL 只作为字面观测（例如合成值 `/fruit/pear`），
绝不访问该 URL。旧版 `stages` 保持兼容；此记录不代表完整连接器行为。

`run_fixture.py` 保留 `request.http_version`（默认 `1.1`）以及夹具顶层
`client`/`server` 的 `ip`、`port`（默认空地址、端口 0），并通过原生公开
API 的连接和 URI 调用传递。`test_runner.py` 中的合成 KAT 使用真实原生生产器，
分别验证版本、客户端/服务器地址和端口可改变公开事务观测；省略值用例分别验证
默认版本、空地址和零端口，错误类型在调用运行器前被拒绝。先按下方命令构建，再运行
`python3 -m unittest verification.reference-regression.test_runner`。这些是离线
合成检查，不是语料回放，也不声称完整复现上游夹具行为。证据和局限见
`verification/gaps/T891-native-request-metadata.md`。
套件还会将合成水果事务经真实批处理生产器送入报告关联，并故意设置错误的 HTTP
预期；报告保留源身份、失败断言和实际阶段调用记录，不会把失败改判为通过，也不会
根据预期推断调用。

原生适配器的 `http_code` 断言与实际观测分离。`http_status_observation` 标明状态来源：公共干预、明确提供的宿主状态，或宿主状态不可用。测试夹具默认值另行标识，不会伪装成已观测宿主结果。无论预期缺失、匹配或失败，阶段记录和原始证据均保持一致。

`run_fixture.py` 通过本地 ModSecurity 3.0.17 公开 API 执行原始回归夹具；不启动监听器，也不发送网络流量。请求和响应通过本地管道传输。批量回放每条源记录只计入一个终态类别。

原生服务器及调试日志以 `server_log_raw_base64` 和 `debug_log_raw_base64` 无损保留。错误/服务器日志与调试日志谓词使用链接系统 `libpcre2-8` 的本地 C++ 小型适配器，匹配 v3.0.17 `modsecurity::Utils::Regex` 的 PCRE2 8 位模式；首次运行时由系统编译器和 pkg-config 编译，不新增项目依赖且不使用 unsafe。夹具表达式按 UTF-8 编码，日志字节不解码。`\\K` 已加入区分 Python `re` 的已知答案。空正则匹配成功，格式错误正则独立标记为 `malformed_input`，空日志是可用证据而非缺失证据。审计日志字节未由公开 API 提供，仍标为 `unavailable_evidence`。

构建与测试：

```sh
g++ -std=c++17 verification/reference-regression/smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner
python3 -m unittest verification/reference-regression/test_runner.py
python3 verification/reference-regression/run_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression
```

采用 PCRE2 重跑原始 780 条本地夹具，结果为 661 条已观测、119 条失败、0 条未处理。失败包括 43 条调试日志谓词不匹配、59 条错误/服务器日志谓词不匹配、9 条解析错误谓词不匹配及 8 条 HTTP 断言不匹配。15 条已观测记录仍有不可观测的非 HTTP 证据；26 条解析错误谓词匹配。原始 JSONL artifact `07a99dc7-1ffd-47c7-a9dd-4a67492e07c1`，SHA-256 `c5606a31da11e4659ce07c5289f5f63d14e16de07e030ecd7948a9471a95cf32`。这些统计并非通过率或兼容性证明。审计日志仍不可观测。

历史 664/116 结果已被此回放取代，不应作为当前证据。此适配器只在隔离的官方/合成本地夹具上执行，不访问在线目标；须分别报告原生规则拒绝、实际谓词不匹配、格式错误和缺失证据。
# Rust 公共 API 回放（增量）

`rust-replay` 是独立的逐行适配器，通过生产 `modsec` 公共 API 执行。
其十六进制帧 stdin 每行表示一个独立用例；每行输出对应的加载/phase-1
结果，保持输入顺序，并避免事务状态泄漏。使用
`cargo build --locked --manifest-path verification/reference-regression/rust-replay/Cargo.toml`
构建，并使用 `cargo test --locked --manifest-path
verification/reference-regression/rust-replay/Cargo.toml` 运行现有控制用例。

本增量仅为传输和 API 冒烟工具，不是完整 CRS 回放。请求帧先传输客户/服务器
地址与端口、HTTP 版本五个可选字节字段，再传输请求正文存在位及正文；缺失与显式空值不同。
响应帧采用追加字段：
状态码、协议、按序响应头和正文分块；各组件的存在性相互独立，`-1` 表示
状态码/集合缺失，`0` 表示显式空集合；缺失协议保持缺失。阶段按请求头、请求体、响应头、响应体、日志顺序执行，
响应变量在相应阶段消费。帧保留分块边界，但引擎当前只接受连续借用正文，
因此消费前会拼接。观测拒绝状态来自阶段 `Outcome`，绝不读取夹具预期值。
有效状态码取自最后一个带干预状态码的阶段 `Outcome`，对应 `regression.cc`
逐阶段执行 `actions()` 更新状态；绝不取自夹具预期。以上仅是本地合成控制测试，
并非实际清单回放；不支持或不可用的输入绝不视为通过。

### Rust 公共 Engine 批量回放

运行 `python3 verification/reference-regression/run_rust_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression`，通过独立 Rust 适配器回放未修改的本地 JSON 回归记录。每条结果保留源路径/索引及完整原始记录（`original_record`）。Rust 加载拒绝与各阶段观测分别报告，均不等同于与原生实现断言兼容。请求正文和响应数据会分别传输并在对应阶段消费；fixture 预期仍保留在原始记录中。本工具不宣称完整 fixture 语义覆盖。


### Rust 适配器的回放忠实度与范围

v3.0.17 上游 JSON 回归运行器位于 `test/regression/regression.cc` 和 `regression_test.cc`。它解析 `rules` 字符串数组，将每个条目及 LF 拼接为 SecLang 源码（`update_rules_from_yajl_node`）；每项测试加载规则前还加载 `SecDebugLogLevel 9`，并按 enabled/resource 条件跳过测试。随后通过事务阶段传入客户端/服务器连接元数据、URI/方法/版本、请求头/正文和响应输入。Rust 适配器保存完整原始 JSON 文件 SHA-256、每条记录在文件中的 UTF-8 字节范围及原始 JSON 编码字节；另保存解码规则条目及 `Engine::load` 收到的精确 UTF-8 字节（条目后跟 LF）。原始 JSON 字节不是 SecLang 源码，二者明确区分。上游配置源 `SecDebugLogLevel 9\n` 也逐例记录，但**没有**传给 Rust 引擎；适配器不声称复现它、enabled/resource 跳过逻辑或其他夹具配置。随后执行请求头、请求正文、响应头、响应正文和日志等可用阶段；不会虚构缺少的设置。

成功观测覆盖请求头/正文、响应头/正文及日志等已执行公共 API 阶段；阶段错误、加载拒绝及不支持输入仍分别分类。每个夹具预期均逐项保留。仅当 `expected.http_code` 且 Rust 返回 `Outcome::Deny { status, .. }` 时比较；其他断言为 `not_evaluated`，不声称已评估夹具断言。响应字段处置区分未提供、不支持和已提供给引擎；只有回放到达相应阶段时才称为已消费。适配器仍不复现 enabled/version/resource 门控或 `SecDebugLogLevel 9`。此前保留的 780 条报告来自旧的 phase-1-only 适配器，包含 639 条加载拒绝、139 条 phase-1 观测和 2 条阶段错误（`replayed: 778`、`errors: 2`）；这些是历史数字，不代表当前全阶段适配器结果，未重新计算。两条历史阶段错误记录为 `action-skip.json` 第 0、2 项，记录 SHA-256 分别为 `72d986338d56e80908d4c50d39e6860fd75d52227b47dcdd890a9c22675be895` 和 `0d1bfa13b34e985406c575ffe30c4f86ab5c7eed1415bb6c215df5fff332743b`；其预期断言仍为 `not_evaluated`，记录未重跑或重新分类。这只是记录回放覆盖，不是语义断言覆盖。

每个预期断言均单独输出 `disposition`、显式 `mapping` 和原始 JSON 预期及现有 Rust 公共观测的来源说明。除 `http_code` 到 `Deny.status` 的明确映射外，不会因断言名称与阶段结果相似就暗中建立映射。非对象形式的预期标记为 `not_comparable`。这不是完整断言覆盖或原生运行器等价。
# 断言比较边界

当前仅支持一种有限的可观察映射：只有 Rust 公共 API 报告 `Outcome::Deny { status, .. }` 时，才将夹具的 `expected.http_code` 与拒绝状态码比较，并记录期望值、实际值及 `matched`/`mismatched`。`Continue` 不代表 HTTP 200；公共 API 未提供响应状态时，该断言仍为 `not_evaluated`。调试/审计日志及其他未映射字段均不评估。这不代表与原生运行器等价，也不代表完整执行夹具。

原生批处理器对畸形或非零退出的子进程结果保留 JSON 安全的 stdout/stderr 片段（每项最多 16 KiB），并记录完整流的字节数和 SHA-256；超时记录保留 subprocess API 已捕获的输出。该输出仅是传输诊断证据，不表示执行、断言或兼容性已通过。

### 有序阶段证据

加载拒绝记录 `attempted=load`、无已完成引擎阶段、明确列出所有未调用阶段为 skipped，并保留加载错误原因。阶段错误记录已尝试阶段、此前按序成功结果（包括 deny/reject 与 continue 的区别）、失败阶段/原因，以及之后明确跳过的阶段。旧格式或畸形诊断保留原文，但尝试/完成状态未知，适配器不会推断。帧错误发生在加载前，不声称调用 Engine。向后兼容字段仅为证据，不是夹具断言结果。

每行保留稳定的 `root`、相对 `path`、从零开始的 `ordinal` 和源文件 SHA-256。Rust 构建或启动失败时，仍为每条可解码清单记录输出一行，并逐键保留预期及未评估状态；文件读取/解码故障单独报告，因为无法可靠恢复记录清单或序号。子进程晚期生命周期失败会将先前行标为不可靠，同时在 `prior_evidence` 保存此前观测，不会把缺失输出变成匹配。工具覆盖仍限于请求/响应公共 Engine 阶段及上述唯一经验证的拒绝状态映射。构建、启动、畸形协议和子进程生命周期故障均为阶段错误，不是断言结果。

### 显式阶段对应投影

`stage_projection.py` 是针对已准备合成记录的独立报告投影。`project_pair(native, rust, declaration, fields)` 要求明确声明套件、版本、根目录、根目录相对路径、源文件哈希、序号、基线、阶段和事务；两侧记录均须匹配声明的来源身份，且观测/实际阶段恰好各有一个匹配项。投影分别保留原始引用、原始记录和每侧断言，并独立比较实际字段；不从断言推断对应关系，也不混合宿主与干预状态。未匹配、不可靠、无效或缺失的观测不能成为通过。

首版实际字段采用封闭模式：仅支持 `status`，其值仅可为 `apple`、`banana` 或 `orange`；未知字段或任意同类型值均无效，不能据此判定相等。扩展模式须增加明确字段契约及 KAT。使用 `python3 -m unittest verification/reference-regression/test_stage_projection.py` 运行合成水果标签 KAT；不执行语料回放。
原生适配器的 `http_code` 断言与实际观测分离。`http_status_observation` 标明状态来源：公共干预、明确提供的宿主状态，或宿主状态不可用。测试夹具默认值另行标识，不会伪装成已观测宿主结果。无论预期缺失、匹配或失败，阶段记录和原始证据均保持一致。

### Native `run_batch.py` 输入（v1）

`adapt_native_batch` 使用 `run_batch.py` 的真实字段：`source_root`、
`relative_path`、`source_sha256`、`ordinal`、`execution`、`child_exit_code` 和
`observation.stages`。清单绑定必须显式提供 `source_index`、确切的生产者
`source_stage` 字符串（例如 `request_headers`）、目标阶段和事务。源阶段缺失或
不匹配时不产生观测；绝不通过缺失的 phase 字段猜测匹配。原始行始终保留。
原生阶段的 `status` 是 FFI 返回码（零表示正常继续），不是 HTTP 状态；仅当
`intervention` 为真时，投影才暴露可比较的 `status`。可靠性还要求生产者阶段调用账本；
缺失或不完整生命周期证据不可用，拒绝/失败记录不可靠。合成果实标签投影测试仅是模式 KAT，
不代表真实原生 HTTP 状态结论。

`adapt_native_batch` 仅在显式的 `modsec-reference-run-batch/v1` 清单与真实
`run_batch.py` 单用例记录的根目录、相对路径、源摘要及从零开始的序号一致时接受。
生产者本身没有 schema 标签，适配器不会伪称其存在。阶段绑定明确指定原始阶段列表
索引、来源 phase、投影阶段及事务。缺失阶段仍缺失；子进程失败仍不可靠；原始记录与
断言分别保留。本测试不会调用语料或 runner。

### 已准备 Rust 生产者入口（v1）

`stage_projection.py` 中的 `adapt_rust_batch` 仅在显式的
`modsec-rust-reference-run-batch/v1` 清单绑定记录根目录、相对路径、精确源文件摘要及序号时，
才接受 `run_rust_batch.py` 记录。每个阶段绑定明确给出源列表索引和阶段标签，以及投影阶段与事务；
不会按位置推断事务，也不会虚构缺失或跳过的观测。生产者阶段记录和断言处置均予保留。
未观测或绑定不符的记录不产生实际值；非完整阶段观测的记录证据标记为不可靠。此功能仅用于报告，
测试使用合成标签，不读取语料。

批处理子进程非零退出时，若 stdout 仍包含结构有效的 JSON 观测（对象且 `stages` 为数组），适配器会保留原始观测、退出码及有界 stdout/stderr，并将用例整体标记为 `failure` / `child_nonzero_result_valid`。有可靠结构化证据的单项谓词照常记录匹配或不匹配；进程非零仍绝不计成功。无效或缺失 JSON、超时、启动失败均不推断观测，相关断言保持未评估。`python3 -m unittest verification.reference-regression.test_batch_inventory verification.reference-regression.test_runner.BatchIntegrationKats` 使用合成夹具检验此行为，不读取或执行官方测试语料。

## 清单驱动配对报告（受限合成观察切片）

`inventory_report.py INVENTORY NATIVE.jsonl RUST.jsonl DECLARATIONS.json` 生成报告而不启动生产者。两个本地批处理生产者现在为每行输出带版本的 `producer_scope`。报告按精确源根相对路径、源摘要及序号关联；保留重复声明、缺失行、重复行和孤立行；校验生产者源码摘要与检出脚本一致，Rust 清单与检出 crate manifest 一致，并核对声明的配置、初始状态、事务顺序、阶段顺序及身份与行内信封一致。旧的未证明输出仍可见但不可用于比较。加载接受性独立于执行；相同拒绝不代表执行。仅唯一且绑定充分、加载被接受的行可进入 `stage_projection`，普通状态/干预观察独立于夹具断言比较；缺失观察仍不可用。测试使用无害合成果实标签，并包含真实生产者调用；不构成语料或兼容性证据。上述证据绑定本地生产者文件及 manifest，不证明可复现 Rust 二进制/构建或 native 运行库版本，这些运行时版本仍不可用，不得从生产者名称推断。

合成控制：`python3 -m unittest verification.reference-regression.test_inventory_report verification.reference-regression.test_stage_projection`。测试端到端覆盖不同目录下同名文件、实际值不同的失败断言、加载接受/拒绝/证据缺失、干预/状态及后续兄弟用例。旧的仅状态报告不支持加载或干预结论；既有断言仍是夹具判定，不代表实际执行等价。更多批次控制见 `verification/gaps/T891-native-request-metadata.md`。

阶段投影 KAT 还会对固定合成 POST/GET 水果夹具调用本地锁定版 Rust 批处理生产器。测试将每个实际 phase-1 结果显式绑定到来源身份和阶段：类型化 `deny(status=418)` 投影为 418，而 `continue` 不会被伪造为状态码。加载拒绝及不可用/启动错误行仍标记不可靠。该测试仅覆盖生产器与投影，不是原生生产器对照或一般兼容性结论。

### Native 干预状态证据与当前验证故障

`adapt_native_batch` 仅在生产者明确标记发生干预，且值为精确的 Python 整数（不含 `bool`）并处于生产者约定的 100–999 闭区间时，才将阶段状态视为 HTTP 状态。干预状态缺失、为 null、非整数或超出范围时，native 记录标记为不可靠；原始记录和生命周期账本仍予保留，兄弟阶段的状态仍可见，但不能用于证明配对可靠。未发生干预时 FFI 返回码 0 仍是非 HTTP 证据，不会使其他完整记录失效。配对比较采用相同的 100–999 状态范围。此处仅为合成 KAT 覆盖，并非语料证据。未关闭的验证故障 `VERIF-REF-REGRESSION-KAT-001` 跟踪针对 [PR #606](https://github.com/ADD-SP/modsec/pull/606) 的发现，包括补充发现 #6358310815。独立审查 #6358216319 早于 #606 合并；合并时另有请求尚未完成；发现 #6358310815 则在合并后提出。这里不声称追溯批准或关闭。

只有每个显式阶段绑定都能在指定源索引处解析到阶段对象，且其源阶段名称与声明完全一致，原生记录才可靠。缺失、名称不符或索引错序的绑定仍保留原始记录、占位投影及兄弟阶段投影，但会将记录标记为不可靠，不能用于证明比较结果。合成内存 KAT 覆盖这些情况及正确绑定的对照。这仅是投影契约证据，不验证任何生产器或引擎。

### 声明级通道台账

`inventory_report.py` 将每个已声明阶段/事务的实际值比较与原生端及 Rust 端的夹具断言分别保留。每个实际字段在测量后标记 `equal`/`different`；仅当两个已绑定观测都明确标记该字段不属于其观测范围时标记 `not_applicable`；已知映射通道缺失时标记 `unavailable`；请求字段没有映射时标记 `unknown_mapping`；声明与位置关联不可信时标记 `untrusted_binding`；来源或执行前提失败时标记 `prerequisite_failure`。仅凭值缺失不能推断不适用。断言作为独立证据原样保留，不能替代测量。阶段返回值不是执行结果，`Continue` 不会被当作 HTTP 200。本报告仅整理现有记录，不代表运行了完整测试套件或兼容性结论。

`inventory_report.py` 的 `declaration_summary` 根据清单中的测试位置及显式配对阶段绑定生成，不依赖 native/Rust 输出是否存在。案例、阶段和预期键分别计数；无法解析的预期声明会明确标出。比较总数仅计量实测的 `equal`/`different` 实际字段；缺失或未绑定观测的配对声明不计入。断言总数统计生产器断言，与实测比较分开。本工具仅报告提供的本地合成/本地制品，不执行引擎，也不证明未列出的阶段、键或兼容性。

定向报告 KAT 使用两个合成水果案例、每例两个声明阶段及两个预期键。测试覆盖无观测、单侧观测、配对观测、摘要不匹配、重复/孤立行及未解析的预期结构；缺失观测不会计为已测量或通过。另生成 780 个位置的合成台账核对声明计数，不读取夹具或运行生产器。这些仅验证 schema/报告行为，不构成通用分母或兼容性结论。

Rust supplied stage 投影会保留生产者记录中明确测得的 `outcome`、
`host_effect`、`message_count`、普通消息文本、`logdata` 及有序 `tags`。
字段缺失仍保持缺失；绝不从预期断言重建这些值。仅保留明确提供的
`messages` 列表。这并未确立 native 生产者字段的含义或消息字段的跨生产者
映射；不支持的比较仍标为不可用。类型化动作结果的状态提取仍仅限于已记录的动作变体。

纯数据组合 KAT 将手工构造的 native 与 Rust 批次记录分别经普通适配器及
`project_pair` 处理。测试确认 Rust 已提供字段及重复标签/消息顺序在规范化后保留；
native 适配器未声明消息字段语义，因此对应值仍不可用。仅当嵌套消息中所有已提供
字段均符合认可类型（`message`/`logdata` 文本、`tags` 字符串列表）时才比较；
畸形条目判为无效，不视为相等。缺失或畸形值不会转换为空值。此类 KAT 不证明生产者语义。
