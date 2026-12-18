# 离线 CRS 回归适配器

## 固定启动声明桥接

`fixed_declaration.py` 仅将不可变的已批准启动配置字节绑定到已检入的
`initial-profile-manifest.json` 声明（包括规范化声明摘要、按序 28 个文件摘要及末尾五项设置）。运行
`python3 verification/crs_offline/fixed_declaration.py` 和
`python3 -m unittest discover -s verification/crs_offline -p 'test_fixed_declaration.py'`。
此工具只验证固定本地元数据；不提供可选路径加载、不读取被包含的 CRS 文件，也不证明原生读取、实际加载或后续阶段使用。生成根与测试框架声明保持独立。此元数据检查不依赖 YAML/PyYAML。

### 源码来源与清单核验

CRS 导出目录可以不含 `.git`：有 Git 元数据时仍可验证精确且干净的检出；`source_provenance.py` 也接受工作树与独立固定的归档清单逐文件完全匹配。参考 `profile.json` 将提交 `af4996c059bb1bdfc269f685b5c816d33027f242` 绑定到归档 SHA-256
`e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0`；`SHA256SUMS` 本身亦由代码固定摘要绑定。经验证的 682 文件导出的确定性树摘要（按相对路径排序并纳入各文件 SHA-256）为
`994c0c04d75d1634eb18c9f6dbacc62d685c98a55e9ea0a26e8d4be59fdac2cc`。
运行验证器并检查状态及逐文件差异列表：

```sh
python3 verification/crs_offline/source_provenance.py /opt/owasp-crs-4.31.0
```

固定清单路径会核对工作树的精确文件集合及每个文件的 SHA-256；缺失、变更、多余文件或错误固定值均保持未验证。此结果证明与可信清单一致，而非直接 Git 验证；归档本身已在主机按 profile 核验，本工作器命令不会重新计算其摘要。归档身份和清单一致性均不能证明原生逐文件读取或规则加载/使用。回归测试：`python3 -m unittest discover -s verification/crs_offline -p 'test_source_provenance.py'`。

## replay 源身份（仅本地合成验证）

`replay.py` 每次调用只读取一次夹具字节，并将同一不可变字节串同时交给解析器和 SHA-256 证据字段。源路径须位于所选证据根目录下，报告（包括每个阶段身份）使用相对路径；缺失或越出目录的路径会明确失败。不同子目录中同名文件因此仍可区分。CLI 以当前目录为证据根目录；请从该目录传入相对夹具路径。程序调用可指定 `root`；省略时，现有入口统一以文件系统根目录（`/`）为证据根，保留完整目录身份。缺失或重复 `test_id` 会拒绝；`--ordinal N` 可按零起始位置选择且必须标签匹配。合成水果标签 stub-runner KAT 仅验证此身份边界，不读取语料、不证明兼容性，也不授权重放官方数据。

## 配对 producer 报告（仅合成控制）

`paired_report.py` 的 `native_observations(replay_json)` 与
`rust_observations(identity, assessment)` 将实际 producer 记录适配为配对报告输入，
再由 `paired_report(inventory, native, rust)` 按路径、源 SHA-256、用例序号、阶段
序号和 producer 关联。保留每条原始 transcript。已完成的空存储通道为 `[]`；缺少
完成、通道或阶段边界证据均为不可用，不会当作空值。回调、宿主阶段状态分别报告，
重复记录不会合并。仅在日志完成且阶段边界确认后评估存储通道 ID。该工具不运行
CRS corpus；仅适用于本地合成良性控制。

## Rust 公开 API 生命周期控制（部分）

`cargo test -p modsec-unit-replay --locked` 包含通过公开 `Engine`、
`RuleSet::transaction` 和 `process_request_headers` 执行的无害已知答案控制。
测试只加载一次合成标签规则，按 GET/POST/GET 顺序创建事务，并断言各事务
的结果及存储消息 ID；另有畸形规则控制，断言引擎返回带行号的加载诊断。阶段可执行桥接现支持 `RESPONSE_STATUS`、按顺序传递的 `RESPONSE_HEADER`（含重复/空值）及 `RESPONSE_BODY`，并通过公开 API 调用响应头和响应体阶段。响应字段必须提供状态码；无效状态/十六进制及孤立帧均为终止错误。可执行已知答案测试使用规则 ID 73101–73103 验证 phase 3/4 正向结果、负向、无效及缺失响应控制。该窄范围桥接测试不代表夹具断言已评估。Python 夹具编码器接受文本 `response_status`、`response_headers`、`response_body`；其他无关字段及未评估断言仍明确报告为不支持。本环境缺少可选 PyYAML（`ModuleNotFoundError: yaml`），故 Python 编码器测试无法运行；Rust 阶段可执行测试独立运行。
这仅验证调用线路，不执行 CRS 规则，也不代表支持所提供的 CRS 配置。
现有 Python/native fixture 适配器保持不变。fixture 到 Rust 的有序阶段桥接、
完整可观察记录对齐，以及原样 setup 加 27 个文件的 Rust 加载配置仍未实现；
不得将其记为通过，也不得据此推断规则接受情况。

本目录定义对所提供 OWASP CRS 回归夹具的离线适配边界。不会修改夹具，也不会运行上游 FTW 客户端/服务器测试框架。`tests/regression/CRS_Tests.py` 会发送 HTTP 请求、发现 Docker 并检查服务器日志，这些机制不符合本项目禁止联网的验证约束。

## 本地阶段适配器

### 绑定来源的原始阶段成对执行器

`original_stage_pair.py` 使用此前解析的惰性 CRS 清单 JSON，不依赖 YAML 运行时；执行前同时验证清单摘要和所选原始 YAML 的精确字节，再按来源路径、测试序号及阶段序号绑定。它保留原始输入/预期映射，只应用已记录的 go-ftw 默认值，并通过 `host_response.plan_stages` 规划 Albedo 响应。随后使用固定的完整 CRS 启动配置在两个本地引擎上执行完整有序用例，不会只运行局部阶段。无法支持的请求/响应语义明确标为 held。

显式客户端在每个阶段后输出 `STORED` 记录：Rust 读取公开事务持有的消息视图；原生参照读取未经修改的 v3.0.17 事务中的有序存储规则消息。`CALLBACK` 是独立通道，不能填补或替代缺失的存储快照。`stored_observations.py` 校验事务/阶段顺序、消息顺序、数量、ID 和完整空快照后，才评估原始 ID 谓词。其他预期类型仍为 held。使用已解析的清单工件运行一个受限来源绑定用例：

```sh
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution --bin modsec-unit-replay
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/explicit-native
python3 verification/crs_offline/original_stage_pair.py \
  /path/to/crs-4.31-local-inventory.json \
  /opt/owasp-crs-4.31.0/tests/regression/tests \
  REQUEST-911-METHOD-ENFORCEMENT/911100.yaml 0 /tmp/crs-911100-0 \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

清单 SHA-256 必须为固定的 `ae9579df1f8dcca89f00e22bdc229be0c166b83bb51d396c896d7dbbd2ca8391`，除非调用者有意更新来源绑定契约。报告含双方实际阶段结果和原始断言结果。每阶段都保留精确原始文件身份及来源树溯源结果。`verified_pinned_archive_tree` 表示完整树与受信任的固定归档清单/配置文件匹配；它不等同于 Git 证明，也不证明任一引擎实际读取了每个文件。Git 溯源、归档溯源和运行时读取回执相互独立。证据完整性与断言成功、行为一致是不同概念：证据完整的失败断言及观测到的分歧仍是可靠观测；缺少原生读取回执、本地连接元数据、宿主生成响应头/connector 细节、未验证的来源树溯源等显式 hold 仍未解决。每阶段 `stored_log_ids` 保持列表形式。当前比较范围是 engine-stage 与显式 Rust 的有序 ID、六阶段返回值及有序存储消息快照；并未声称覆盖 §5.3 的所有结果类别。

执行器也会通过 `engine_stage.encode_stage_records` 使用预解析输入，并调用 `modsec-unit-replay --stage --file-profile … --ftw-host`。该宿主模式依据固定 connector 的 `ngx_http_modsecurity_pre_access.c`，在读取请求体后调用请求体处理，即使请求体链为空。默认通用阶段策略保持不变。报告将该 file-profile 观测与六阶段显式配对客户端观测分开保存；观测到的分歧作为分歧报告，不会仅因结果不一致而转为 held。

在验证环境安装固定版本解析器（不属于生产引擎）：

```sh
python3 -m pip install -r verification/crs_offline/requirements.txt
python3 -m unittest discover -s verification/crs_offline -p 'test_*.py'
```

PyYAML 6.0.2 是成熟版本（发布于 2024-09-29），采用 MIT 许可；选择它是因为缩进正则无法忠实恢复 YAML 语义。适配器使用 `yaml.safe_load`，不启用任意 Python 对象构造器。该依赖不是 Rust/运行时依赖。可复现环境应使用上述精确版本，并在运行记录中保留常规包管理器来源及哈希。

`adapter.py` 按原顺序物化每个用例和阶段，保留来源/测试/规则标识、完整解码后的 FTW `input` 映射及原始 `output` 谓词映射。文本请求/响应值提供 UTF-8 字节视图；缺失字段保持缺失，任意嵌套值仍可从 `input` 读取。须保留并哈希原始夹具以提供字节级证据，解码后的 YAML 不能替代源字节。v3.0.17 的 `processURI` 只接受数字版本（`1.0`、`1.1`、`2.0`）：其实现会自行拼接 `HTTP/` 生成 `REQUEST_PROTOCOL`。离线测试 runner 将 FTW 的 `HTTP/1.1` 明确映射为 `1.1`，数字版本保持原样；拒绝格式错误或其他 token。这样观察值是 `HTTP/1.1`，而非错误的 `HTTP/HTTP/1.1`。该映射仅用于测试适配器。连接映射及本地环回默认值不变。

## 来源与清单

所提供树为 `/opt/owasp-crs-4.31.0`；任务书指定 CRS 提交 `af4996c059bb1bdfc269f685b5c816d33027f242`。该目录没有 `.git` 元数据，因此无法在本地验证提交身份。将生成的清单视为固定来源证据前，须通过获准的离线来源流程核实夹具树与该提交一致。使用以下命令生成确定性清单（相对路径、SHA-256、测试 ID 及阶段计数）：

```sh
python3 verification/crs_offline/inventory.py /opt/owasp-crs-4.31.0/tests/regression/tests
```

结构化清单使用现有安全 YAML 解析器，不执行夹具内容。每个相对路径记录源 SHA-256、解析后的测试序号和标签、所有有序阶段序号、原始输入及预期。重复标签/ID 由路径和序号区分。读取、解析及不支持情形以明确状态保留，不静默省略。输出按路径排序且可重复。此身份清单补充 `RECONCILE.md` 中 `(suite, revision, source, ordinal, hash)` 对账契约；它本身不生成 runner 比较，也不声称发现过程穷尽。`engine_stage.py` 调用账本记录实际调用和结果，不能替代声明的测试/阶段清单。后续协调器须按稳定来源身份及序号/哈希连接账本，保留未匹配/错误行，不能从计数推断覆盖。合成 KAT 仅验证该边界；这不是 CRS 回放或兼容性证据。

## 本地回放契约

每个 YAML `tests[]` 条目是一个用例；其 `stages[]` 按顺序属于同一用例。必须保留所有阶段，包括响应输入。通过引擎进程内事务 API 处理每阶段的 `input`。禁止使用 `dest_addr`、`port`、HTTP 客户端、子进程、Docker 或夹具定义的外部目标。method、URI、协议版本、headers、body/data 和任何响应字段均须按引擎 API 接受的字节/值保留。缺少 method 或 uri 时拒绝重放。公开 API 要求 version 参数，故缺失时显式映射为 `1.1`，报告用 `version_synthesized: true` 标出。缺少 headers/body 时 API 收到空值，并在报告中标明字段是否提供。缺少 response_status 的响应正文会被拒绝。dest_addr/port 是传给 processConnection 的连接元数据（缺省值明确记录），不是网络目标；不会建立连接。

对相应阶段的进程内观测记录评估 `output` 谓词。尤其是 `output.log.expect_ids`/`expect_id` 和 `no_expect_ids`/`no_expect_id`，断言该阶段事务日志中规则 ID 的存在或缺失；`output.status` 等其他输出字段是独立谓词，不可替代日志谓词。保留测试/用例/阶段标识；不支持的谓词须报告为不支持，不能判通过。即使引擎尚不能实现某谓词或输入字段，也须运行完整夹具清单。

适配器须捕获 §5.3 所要求的完整可观察记录（加载结果/配置/规则；每阶段宿主结果、错误/提前终止、匹配/捕获、规则/动作效果、变量/集合、干预及日志）。用相同本地夹具/配置/初始状态及阶段顺序比较 Rust 与 v3.0.17 参考实现。参考调用方必须是进程内 API 绑定，不能使用上游网络测试框架。本仓库初始快照没有参考适配器或引擎，因此本文档不代表已有兼容运行器。

上游回归默认配置并非引擎启动配置。`conftest.py` 默认选用 `modsec2-apache`；`config.ini` 配置框架/日志位置；测试假定文档所述 DetectionOnly 配置及其他 CRS 调优值。适配器必须分别明确表示 CRS setup、包含顺序、引擎启动配置及逐用例阶段输入。不得从 FTW 夹具推断启动设置或静默继承框架默认值。运行报告记录精确 setup 和生效规则包含范围。

## 检查过的参考文件

- `tests/regression/README.md`：上游 FTW 需求及 DetectionOnly 测试配置。
- `tests/regression/conftest.py`：默认框架配置选择。
- `tests/regression/CRS_Tests.py`：一个 FTW 测试会逐阶段请求，并通过服务器标记检查日志。
- `tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml`：每个 `test_id` 含有序阶段和显式 `expect_ids`/`no_expect_ids` 断言。

以上观察来自所提供的夹具副本；本地缺少 `.git` 元数据是来源验证限制。

## 固定原生参考配置（实验性）

`profile.py` 按官方数字顺序生成明确配置：先包含 CRS 官方 setup 示例，再包含全部 27 个 request/response 规则文件。缺少文件时失败，不修改 CRS 内容。运行示例见英文版 README。该配置是仅供测试的参考配置，并非 FTW 的 DetectionOnly 服务器配置。当前 runner 仅演示加载配置并执行一个合成 GET；请求建模不完整可能触发 CRS 规则，因此输出只是观测，不代表干净请求兼容。当前环境加载成功（27 个规则文件；返回值 854）。不声称已完整运行 CRS 测试。

runner 另通过公开的 `ModSecurity::setServerLogCb` 文本回调输出实际诊断消息，与 `m_rulesMessages` 分开；这是正常宿主日志回调，不是引擎插桩。合成请求使用 `GET`、版本 `1.1` 和 Host 头。应检查实际输出，不能预设不产生日志。

`test_native_runner.py` 将适配器编译并链接到已安装、未经修改的 v3.0.17 公开 API，测试合成 POST 匹配/GET 不匹配、精确规则 ID、`nolog` 以及无效规则加载失败。正向规则日志动作通过 `Transaction::m_rulesMessages` 暴露；服务器诊断回调并非审计日志回调，不应期待其收到规则审计事件。这些是适配器已知答案测试，不构成 CRS 兼容性证据。

`test_replay.py` 使用本机 CRS 配置回放真实 FTW 用例 `944140.yaml` 的 test 16。单阶段预期规则 944140 不出现；原生公开 API 未观测到日志 ID，断言通过。判别性控制分别验证“应出现但缺失”会失败，以及“不得出现但实际出现”会失败。这只是有限的日志 ID 检查，并非完整阶段兼容性。请求头映射按顺序作为名称/值对传给 `Transaction::addRequestHeader`，不会替换或补入 Host。FTW YAML 对象模型无法保留重复的相同映射键；适配器目前只接受字符串到字符串的请求头映射。基于 argv 的探针无法表示含 NUL 的头值；此类输入应归类为输入保真失败，而非引擎断言结果。不会使用夹具中的目标地址。按英文 README 创建 `/tmp/crs.conf` 与 `/tmp/nrunner`，并在固定 PyYAML 虚拟环境中运行 `python3 -m unittest discover -s verification/crs_offline -p 'test_*.py'` 可复现。


## 事务存储观测与缺失字段

原生事务 `m_rulesMessages` 是有序的规则消息存储通道。服务器回调记录属于不同的宿主回调通道：事务已存储消息时回调仍可能为空，反之亦然；必须分开保留和报告。夹具字段缺失不等于显式空值，也不等于 FTW 框架默认值。报告须区分不支持的输入/谓词、不可用观测、已观测到的空值和断言失败；仅当通道观测得到确认后才评估相应断言。

## 选定多阶段观测（非兼容性结论）

范围受限的离线序列运行使用生成的 27 文件配置和原生 v3.0.17 runner，覆盖两个选定多阶段用例（共 8 项预期日志 ID 断言）。8 项预期 ID 断言全部失败。这仅记录所选夹具的观测断言结果，**不**证明 CRS 兼容性、官方行为差异或完整测试套件结果。原因和归因仍待调查。复现时保留原始运行报告及夹具清单；不能仅据此推断引擎缺陷。适配器/配置/原生已知答案控制在本地测试中通过，但仅能证明传输与观测行为，不能证明夹具兼容性。
# Rust Engine 阶段桥接（有限已知答案路径）

`engine_stage.py` 使用离线适配器解析阶段记录，并向 Rust `modsec-unit-replay
--stage` 程序发送 UTF-8 安全的十六进制帧。规则仅发送一次，阶段保持顺序；Rust
消费者加载一份不可变规则集，并为每阶段创建事务。仅对本地提供的良性夹具运行：

```sh
cargo build --locked -p modsec-unit-replay
python3 verification/crs_offline/engine_stage.py fixture.yaml rules.conf TEST_ID \
  --runner target/debug/modsec-unit-replay
```

支持 method、URI、version、有序请求头和文本请求体 data/body。请求头 pair 列表保留重复名称和空值；普通 YAML 映射受 YAML 重复键模型限制。输入按 UTF-8 编码为字节并以十六进制分帧，不做规范化。BODY 帧保留缺失与显式空值的区别，也可承载任意字节。Rust 仅对非空字节执行请求体阶段，与所提供 v3.0.17 runner 声明一致（`appendRequestBody` 和 `processRequestBody` 均受 `!body.empty()` 条件保护）。头部和请求体阶段使用 Rust 公共 Request/Transaction API。未支持字段及未执行预测会明确列出；Rust 输出包含实际加载诊断、头/体阶段结果和消息 ID。证据仅限选定本地良性夹具与已知答案，不代表完整 FTW 或 CRS 兼容性；不会执行语料事务。通用 FTW 适配器和原生参照运行器不变。

公共引擎阶段桥接现在会在各事务已有的请求/响应阶段之后调用第五阶段日志处理。`LOGGING` 观测报告引擎实际结果、审计资格（`true`/`false`/`unavailable`）及累计消息规则 ID；不会派发或写入审计记录。规则加载失败仍作为加载失败处理；除非另行评估，夹具断言仍明确标记为未观测。

真实 Rust 阶段生产者的水果标签已知答案控制位于
`verification/unit-replay/tests/stage_stream.rs`，运行命令：
`cargo test --locked -p modsec-unit-replay --test stage_stream fruit_controls_bind_supplied_protocol_headers_and_phase_five_to_each_stage`。
测试提供两个有序阶段、HTTP/1.0 请求协议、重复的 `X-Fruit` 请求头（含空值），并核对 apple/pear 规则 ID。负向控制分别修改实际提供的协议及 pear 头字节，并要求对应规则 ID 消失。仅 phase 5 触发的消息不会出现在更早阶段观测中，只在 headers 之后的各阶段 `LOGGING` 转录中出现。这只证明合成规则下桥接传输及生产者行为，不证明 FTW 断言或与 v3.0.17 兼容。已有加载失败/部分转录控制保持独立：加载失败不产生 phase-5 观测；缺失行是 unobserved，按策略跳过的空请求体是 `not_called`，而已观测的空消息列表是空值、不是 unavailable。事务存储消息与宿主回调记录互不替代。本桥接器未实现响应协议映射；此处提供并核验的是请求协议。未打开或运行任何语料。

## 仅报告用途的清单关联

`prepared_ingress.py` 为已准备的合成生产者记录提供纯入口。调用 `ingress(inventory, records, root=..., digest_source=...)` 时须提供明确的调用方证明；记录也必须逐字包含这两项绑定。仅接受根目录内的绝对路径或相对根路径，并要求精确匹配清单摘要及严格的非负整数序号。绝不按 basename 关联。原始记录、未知断言、失败、重复行以及生产者/本机返回码均予保留；未绑定记录说明原因，绝不会被视为通过。此模块不执行 runner、回放、夹具解析或谓词。KAT：`python3 -m unittest discover -s verification/crs_offline -p 'test_prepared_ingress.py'`（仅合成水果标签）。

`join_ledger.py` 将已保存的清单 JSON 与既有阶段报告数组关联（参数 `--inventory`、`--reports`）。它不调用引擎、不解析夹具，也不评估谓词。按路径/序号/源哈希精确关联；重复身份不会折叠，并会标记。完整报告（含原始转录编码）、清单状态、阶段调用账本、转录完整性评估、传输/读取/超时/解析故障标记和断言评估状态均保留。缺失及额外报告明确列出。传输可靠性、转录完整性和断言评估相互独立；进程退出码为零不代表完整或成功。谓词支持与评估属于后续增量。

合成定向 KAT：`python3 -m unittest discover -s verification/crs_offline -p 'test_join_ledger.py'`。无需引擎可执行文件或语料。

#### 生产者到谓词投影的 KAT 与证据失效

`test_engine_stage_kat.py::test_predicate_projection_consumes_real_producer_output_and_changed_evidence` 构造合成水果标签用例，调用真实 Rust `--stage` 生产者，再将其 stdout 交给谓词投影。只改变水果头值便会改变存储 ID，并使正向与反向 ID 谓词从通过变为失败；phase 5 标记仍单独观测。按上文说明用固定 `requirements.txt` 建立临时 Python venv，并执行 `cargo build --locked -p modsec-unit-replay` 构建生产者。若生产者转录格式、存储消息通道、投影语义或规则/阶段帧变化，须重跑该 Python KAT 及 Rust 测试 `fruit_controls_bind_supplied_protocol_headers_and_phase_five_to_each_stage`。这些合成检查不验证宿主状态码谓词、语料行为、完整套件或引擎兼容性。

适配器的可选 `--file-profile-root` 路径仅运行固定的本地水果配置（`main.conf`、随后 `a.conf`、`b.conf`）；它使用 `--stage --file-evidence` 调用 Rust，并保留生产者原始 stdout/stderr 与来源回执。只有有序解析路径、精确预期字节、长度及生产者身份均匹配时结果才完整。默认内联 `RULES` 模式保持不变。入口 KAT 还验证文件顺序不符和加载失败的结果。此为合成适配器一致性检查，不代表语料或引擎兼容性证据。

#### 配对存储 ID 报告（仅报告）

`paired_report.py` 按精确源路径、SHA-256、测试序号、阶段序号及生产者身份，分别绑定 native 与 Rust 观测，并保留原始生产者记录。身份键有效但不匹配清单的记录会以键、原始记录和索引保存在 `unmatched`；键无效的记录保存在 `malformed`，重复记录仍分别保留。身份匹配本身不能证明生产者真实性或来源归属。只有明确确认日志阶段已完成、存储通道可观测且 native 阶段边界已到达，才评估 ID 谓词。已完成的空有序 ID 列表是有效观测；缺行、仅有回调记录或日志/边界不完整均为不可用，不能当作空值。保留重复 ID 和顺序。预期谓词、状态码、回调及传输状态不能替代实际 ID。

`producer_conversion.py` 提供有限的转录到报告路径。`discover_source(inventory, path, ordinal)` 从清单唯一解析来源身份及摘要；`convert_native` 和 `convert_rust` 校验 LF 分帧、加载完成、生命周期/阶段记录，再仅提取各生产者的存储规则 ID 通道。将两组行分别传给 `paired_report`。这不是 runner 编排、真实性证明、通用 FTW 支持，也不声称任意来源归属已获证明。合成水果 KAT：`python3 -m unittest discover -s verification/crs_offline -p 'test_producer_conversion.py' -v`。

运行普通合成水果测试（不访问语料或 runner）：`python3 -m unittest discover -s verification/crs_offline -p 'test_paired_report.py' -v`。报告将 `missing`、`unsupported`、不完整/未证明来源与完整观测分开；仅当每个生产者恰有一条完整记录时才比较实际 ID。断言结论与比较相互独立：相同的失败断言可能对应相同或不同实际值。KAT 覆盖不同源文件中重叠序号、生产者行重排、相同/不同实际值下双断言失败、重复行歧义、不可用状态，以及既有阶段、空值和未匹配控制。`paired_report` 接受标准化行；有限的 `producer_conversion` API 转换生产者转录，但不证明真实性、不运行 fixture，也不构成兼容性证据。此前将谓词/回调/状态码/传输状态替代实际有序 ID、将缺失日志/阶段边界当作空列表，或丢弃未匹配生产者记录的结论均已失效；保留原始引用，并将断言标为尚无依据，直到获得新的配对记录。

### 回放身份与准备阶段元数据

`replay.py` 对缺失标签及重复 `test_id` 的歧义选择报错。使用 `--ordinal N`（`tests` 中从零开始的位置）明确选择，并验证所选条目标签匹配；无效或不匹配序号会报错。报告保留解码后的根/测试/阶段元数据，以及每个有序阶段的身份、输入和原始输出预期。未知嵌套键会保留，不推断断言结果。这保留的是解析后的 YAML，不是源字节；请另行保留并哈希夹具。合成水果标签、双阶段 stub runner KAT 不检查语料内容、不执行真实回放，也不构成兼容性证据。

## 初始配置来源清单

使用以下命令生成确定性的纯来源记录（不读取 FTW 场景或规则载荷）：

```sh
python3 verification/crs_offline/initial_manifest.py /opt/owasp-crs-4.31.0 verification/crs_offline/initial-profile-manifest.json
python3 -m unittest discover -s verification/crs_offline -p 'test_initial_manifest.py'
```

清单记录 setup、按序包含的规则源文件以及上游回归 README/conftest/config.ini 的哈希。它复用 `profile.py`，记录其 27 个文件的加载顺序，并与 FTW 文档中的 DetectionOnly 及 SecAction 900005 设置区分。上游 `conftest.py` 默认 modsec2-apache；本记录明确选择 `modsec3-nginx` 元数据节及其日志路径。README 说明应将调优规则加入 setup，但不能证明该规则已注入或应用于本地生成配置。此环境无法取得已安装运行时的有效 setup，故明确标记不可用，不按文件名推断应用状态。CRS 版本及提交号是任务指定元数据，无法从本地 git 元数据独立验证。

生成器从 README 提取并校验 900005 文档设置，并校验 conftest 默认值及所选配置节；事实变更或缺失时失败关闭。它还会校验观察到的生成包含顺序。KAT 仅使用临时合成水果数据，覆盖正确顺序、重排/缺失漂移拒绝、元数据缺失、错误版本、设置变更及错误 harness 选择；不运行场景或规则，也不构成引擎行为证据。

#### 显式本地文件配置启动（仅合成 KAT）

Rust 阶段可执行程序另提供显式文件模式。根路径是本地 CLI 参数，绝不从夹具或阶段帧读取；该模式拒绝 `RULES` 帧。内存模式（`--stage` 加一条 `RULES` 帧）保持不变。对隔离的良性文件树运行 `target/debug/modsec-unit-replay --stage --file-profile /absolute/local/root.conf`，并从标准输入提供普通 `STAGE` 帧。程序调用公开 `Engine::load_file`，因此本地 `Include` 顺序、配置和缺失 include 错误均来自真实引擎。独立的 stderr `file_profile` 标记标识所选根文件，不改变已有 stdout 转录。配对原生 runner 接受相同的 `--file-profile LOCAL_ROOT` 选择器（`native_runner --file-profile /absolute/local/root.conf`）。不得传入语料路径或由阶段数据控制的路径。范围内 KAT 为 `explicit_file_profile_loads_in_include_order_and_reports_missing_include`：合成水果规则断言两种 include 顺序结果及真实缺失 include 错误。它不是语料或兼容性运行。

可复现的可执行双端 KAT（需要本地 v3.0.17 开发库、`pkg-config`、C++17
编译器和 Cargo）：

```sh
python3 verification/crs_offline/file_profile_pair_kat.py
```

脚本构建现有 native stage producer 和 Rust 公共 producer，仅创建临时的良性水果标签文件，断言实际有序规则 ID、反转 Include 顺序、全新匹配/不匹配事务，以及缺失 Include 的显式失败（失败前两端均不得输出事务结果）。配置输入、成功加载计数和有效规则观测分别核对。不使用语料、网络或安全场景。

### 合成文件配置配对 KAT

`test_static_file_profile_pair.py` 使用同一份不可变水果夹具字节和固定的三文件配置树运行两个本地生产者。每个生产者只加载一次配置，并在新事务中依序观察两个阶段。Rust 来源收据单独核验；原生调用、加载器输出、标准输出、标准错误及退出状态分别保留。单个 `paired_report` 按夹具摘要、测试序号和阶段序号关联双方实际观测。生产者断言处置与保留 ID 的有序比较彼此区分。此范围有限的本地 KAT 不构成兼容性声明，也不表示 Rust 能证明原生文件读取。缺失、格式错误、被更改或不存在的证据均不可用，不算已验证配对。

### 有序实测阶段结果（合成水果 KAT）

Rust 阶段评估保留每次实际阶段调用结果及独立的终止审计决策，作为带原始记录的有序观测。原生回放也保留实际 request/response 调用组返回值和 phase-5 logging 返回值，通道标记为 `native_api_call_return`，并与事务规则消息及回调日志分开。这些是 runner/API 返回值，不是 HTTP 状态码，也不能与 Rust 阶段结果互换。缺失调用组仍表示缺失；原生进程返回码和阶段边界是独立证据。`test_replay` 含正向及缺失控制。使用上文固定 Python 环境运行定向测试；子适配器通过该环境的解释器（`sys.executable`）启动，以继承其固定 PyYAML。

静态文件配置 KAT 还会捕获同一双阶段水果生产者的实际原生输出，再仅修改已输出的 request 和 logging 数值字段为无效值，并将这些字节交给回放解析器。测试确认原始行保留且阶段证据无效，并包含缺失 request 行控制。该仅请求配置下生产者不会输出 response 调用行；因此该通道明确标为不可用，不伪造或声称通过变异测试。

原生公开 runner 还在每个实际生命周期调用点输出附加 `PHASE` 行，包含事务公开
`m_id`、具体调用及其整数返回值。因先前错误或空正文而跳过的调用明确标为
`unavailable`。这不同于可能包含请求正文处理的旧 `BOUND/HEADERS` 请求聚合。
native KAT 还覆盖双阶段响应用例：响应头调用成功，第一阶段提供非空响应正文；测试将每条实际返回行绑定到该阶段的 `TX` 事务 ID。第二阶段空响应正文仍标记为 `unavailable`。该用例通过真实回放生产者运行，但这些行尚未进入跨生产者关联报告。

## 事务关联 KAT（仅命名合成用例）

`association_trial.py --named-fruit-kat` 是 producer/consumer 关联已知答案
测试，不是 CRS 回放。它只调用明确的本地 native 与 Rust producer 模式；每个
producer 各构造两个水果标签请求事务，并保留原始流和逐客户端 JSON 记录。公开
事务 ID 将构造、启动 getter、实际阶段/日志返回值及保留消息上下文关联；native
回调按其公开事务 ID 独立连接，并与原始消息字节核对。即使规则 ID 相同，consumer
也会拒绝缺失、重复、阶段交换及冲突关联；有效关联下真实不同的保留消息会报告为
差异。声明设置与有效 getter 观测保持区分。使用私有输出目录和已构建 producer：

```sh
python3 verification/crs_offline/association_trial.py --named-fruit-kat \\
  --native /tmp/native_runner --rust target/debug/modsec-unit-replay \\
  --out /tmp/fruit-association
```

producer consumer 会将验证过的阶段/值收据交给 `paired_report.py`；输出的
`paired_report` 保留各客户端事务 ID、原始阶段结果及保留消息记录，仅按夹具/阶段身份
配对。原始结果与预期断言判定保持分离。只有双方客户端绑定的日志观测通过关联验证，
报告才可能完整且一致。水果标签只是普通本地合成数据，不是持久身份。公开响应/正文
阶段绑定仍不在此窄 KAT 范围内；本测试不声称运行过任何官方测试集。

命名为 `synthetic-local-loader-kat-v1` 的测试使用外部仅含来源信息的 `fruit-loader-manifest.json`，声明共同配置根目录、引擎设置、本地夹具源文件及包含顺序。Rust 实测 `SOURCE` 回执包含实际加载读取的请求路径与解析路径字节、规范祖先链、有序索引、字节长度及 FNV 字节观测值。验证器将这些信息与清单声明的预期配置逐项核对；FNV 不代表密码学完整性证明。原始输出继续保留。Native 执行目前没有实测的逐来源读取/祖先回执；native 夹具或配置身份不能证明其实际读取文件。此 KAT 仅为良性合成本地一致性测试。完整配置集成仍需绑定适用的外部配置清单、设置及包含顺序，并取得恰当测量的 Rust/native 来源证据；本测试不满足完整 CRS 集成或兼容性义务。

可选的 `association_trial.py --named-fruit-kat` 报告将已验证的启动 getter
记录绑定到每个合成阶段，并记录逻辑配置标签、所提供声明字节的 SHA-256
（不是 native 实际读取摘要）、生产者专属 load instance，以及彼此分开的声明设置和
实测设置字段。Native 配置存在性 getter 仍不可用；不会把 FNV 观测提升为 SHA-256。
原始阶段记录予以保留。此有限测试不证明引擎实际文件读取来源，也不证明完整配置已加载。

通用 `paired_report` consumer 对每条可比较观测均要求 inventory 中存在 `load_identity`
及显式事务关联收据：生产者 load instance 与逻辑配置身份必须精确匹配，且必须存在启动
观测。收据缺失、未声明或跨配置时，观测不可用于规则 ID、断言或比较。不存在未绑定仍可
比较的旧模式；旧记录仍保留，但标为不可用。有效测量和配置声明存在性是不同证据；缺失、明确未设置、未知及
实测为 false 不得混为一谈。

### 固定配置的同次加载元数据关联

`same_load.py` 提供 `same_load(profile, inventory, run_id, receipts)`，仅将不可变固定声明与外部采集的逐实现加载回执进行报告关联。回执须包含运行标识、规范源根目录、固定声明 SHA-256、实现方、实测加载实例 ID 和观测。同一配置字节的不同实例仍分别记录。`native_read_receipts` 在加入经过验证的回执模式前会被拒绝；现有客户端不提供此类回执，因此原生源读取证据明确为 `unavailable`，不会从清单伪造。除非另行实测，有效设置和来源信息仍不可用。本工具不关联事务、不证明源文件读取，也不声称多次加载是同一次加载。仅接受固定配置（2165 字节，SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`）。

运行元数据 KAT：`python3 -m unittest discover -s verification/crs_offline -p 'test_same_load.py'`。测试使用合成回执和实际固定配置声明，只验证关联逻辑，不证明引擎加载或 CRS 兼容性；不会输出规则语料。
运行 `python3 verification/crs_offline/actual_same_load.py` 可执行有界的真实仅加载演示：分别调用现有固定配置 Rust 与 native 客户端各一次，记录进程级加载实例标识及允许的汇总观测，并关联到固定声明。Rust 客户端报告现有的 29 次读取计数和根文件字节匹配结果；此适配器不暴露逐文件字节。Native 源文件读取收据及事务来源仍不可用。这是两次独立加载，并非同一次共享加载。报告仅输出汇总元数据和摘要。

#### 保留实测字段与 T1050 修正

#### 双生产者水果标签 KAT

合成公共 native 夹具现经由常规 `convert_native` 入口转换，再与仓库内 Rust 阶段生产者结果一起进入现有配对报告。适配器先校验实际返回记录、引擎状态、事务 ID、消息位置及快照/消息数量，再设置可用性字段。复现固定夹具测试：
`PYTHONPATH=verification/crs_offline python3 -m unittest test_producer_conversion.ProducerConversionTests.test_two_measured_fruit_producers_join_without_invented_load_receipts`。
相关回归为 `PYTHONPATH=verification/crs_offline python3 -m unittest test_producer_conversion test_paired_report`。证据和限制见 `verification/gaps/CRS-RETAINED-FRUIT-PAIR-001.md`；合成观察缺少加载/关联回执，比较结果仍不可用。不声称兼容性、真实性或覆盖率。

此前 #768 实现关联了进程/加载身份，却只保留了每个客户端汇总数据的子集，因而无法审查完整阶段计数、ID 摘要、链总数及有效设置。`actual_same_load.fields()` 现在要求每项必需字段恰好出现一次且格式有效，并将完整观测保留在其原始加载实例上：完整阶段数组（包含 Rust/native 两种空格形式）、SHA-256 键、链计数及五项 Rust 有效设置。重复矛盾、格式错误或设置不完整均拒绝；不会从声明填补测量值。Native 读取回执及来源信息仍明确不可用，不会从汇总计数推断来源或一致性。

运行精确格式合成 KAT：`python3 -m unittest discover -s verification/crs_offline -p 'test_actual_same_load.py'`；关联回归：`python3 -m unittest discover -s verification/crs_offline -p 'test_same_load.py'`。KAT 覆盖完整 Rust/native 客户端记录，以及缺失、格式错误、重复和矛盾字段的反例。§5.5 记录为 `verification/gaps/T1050-startup-aggregate-retention.md`。真实关联结果仅使用经审查的固定配置启动、仅加载客户端；不读取场景内容，也不执行事务。

同一实例观测还携带 `raw_aggregates`，仅含该生产者输出且通过校验的允许字段原始词元（Rust 的 `load`、`receipts`、`id_buckets`；native 的 `profile_loaded`、`marker_placements`，以及共同汇总和设置字段）。类型化字段保持原样。两端阶段统计均为有效直方图不含无效 phase，因此满足 `sum(bins) + invalid_phase == groups`；无效 phase 仍保留且不影响该恒等式。未知输出词元及其他进程输出不会保留。Native 读取回执/认证仍不可用。

当前固定 profile 的精确原始汇总字段及旧 native 投影/摘要的协调说明，见相邻 `verification/enrollment-readback/README.md` 及其中文版：历史 `0,0,182,294,43,105,13` / `85aa…` 来自 `eb6b1ef8` 之前按生命周期 phase 编号的 probe；本次运行两端均发出 `0,182,294,43,105,13,0` 和 `037e…` 摘要。该结论由源码投影变更支持，不是推断行为一致。
#### 生产者 transcript 转换器契约

`producer_conversion.py` 接受当前 Rust `STAGE ... audit=<decision> <IDs>` logging 记录，以及明确支持的旧式 `STAGE ... <IDs>` 记录。它保留当前 audit 决策（`true`、`false` 或 `unavailable`）和有序存储 ID；旧记录的 audit 保持未知（`None`），不会填入默认值。Native 转换器接受当前 PHASE/TX/BOUND/RETAIN 存储消息回执及旧式 request/rule/stage 投影。回调 `log` 消息仍为独立通道。两种转换器均拒绝格式错误、不完整或有时间顺序缺口/倒退的回执；不会通过排序把错误输出伪装为有效。此处兼容性仅指转换器 framing，不代表引擎一致性或测试套件结论。复现：`cd verification/crs_offline && python3 -m unittest test_producer_conversion.py`（仅合成 fruit-label KAT）。

# 配对报告的期望覆盖范围

`paired_report.py` 当前仅评估 `log.expect_id(s)` 与
`log.no_expect_id(s)`。其他原始期望类别及未知 log 谓词会保留为
`not_evaluated`；混合期望会得到 `partial_pass` 或 `partial_fail`，不会被当作
完整断言结论。空或缺失的断言不可用。完整阶段仍要求两个生产方均有唯一且完整的
观察记录，并且所有记录均可关联。旧报告只是观测子集，不代表原始测试阶段完整通过。

运行手工构造的确定性控制：

```sh
cd verification/crs_offline && python -m unittest test_paired_report
```

### 阶段关联与启动观测（PR #913）

当前 native PHASE/TX/BOUND/RETAIN 转换会独立保留实测启动状态与调用方提供的有效加载回执。配对时二者必须一致；矛盾时不提供比较或断言。两阶段端到端合成 KAT 包含重复 ID 和回执变更控制。旧 transcript 形状只能证明其实际发出的字段，不会凭空产生启动来源信息。依赖有歧义或阶段错位关联的历史记录，在受影响阶段应视为未验证；本次未重跑或重分类历史运行。详见 `verification/gaps/T1050-stage-receipt-linkage.md`。这些仅是离线适配器控制，不是生产者、引擎或套件结果。

**T1051 部分实现：** `bind_load_observations` 按精确路径、摘要、测试序号、显式阶段序号和生产者，关联调用方单独提供的启动/加载事实；缺失、重复、额外、格式错误或冲突绑定均拒绝。即使加载标签相同，也保留阶段位置。Rust LOAD/STAGE 转录本身不包含独立 ENGINE_STATE 观测，因此旧记录仍为未知，除非另行提供观测。Native 注册仍是独立的 native 专属观测。合成 KAT 不构成生产者真实性、套件或兼容性证据；未测字段保持未知。

### 独立的加载声明输入（T-1830）

`paired_report(..., load_declarations=...)` 接受独立于清单预期的声明。
`entries` 中每项以 `path`、`sha256`、用例 `ordinal` 和 `stage_ordinal`
绑定到 `producers` 映射。每个位置必须且只能解析一次；缺失或重复位置均保持
不可用。这只证明关联，不证明真实性；不会从声明推导测量值。

使用固定的验证专用依赖（Python 3.11）复现：

```sh
python3.11 -m venv .venv
. .venv/bin/activate
python -m pip install --requirement requirements.txt
python -m unittest discover -s . -p 'test_producer_conversion.py'
```

### 跨适配器准入边界（不可用）

本适配器转换的位置尚未进入 `verification/reference-regression/inventory_report.py` 的
`receipt_admission.admit`。两种接口没有共同声明的身份/位置契约：本适配器使用自身的清单和
producer 关联结构，而 reference-regression 准入要求 `files[].tests[].identity` 及成对的
native/Rust 行封套。目前没有经过核验的转换器到准入桥接，可提供按侧区分的来源、阶段和注册证据。
因此这些转换位置对于 reference-regression 准入明确保持不可用；不进行字段改名或推断身份。
首个缺失边界是将转换后的位置记录显式、类型化地映射到保留的清单位置，并按每侧实际来源身份、摘要
及阶段证据验证。这不构成套件结果。

范围受限的负边界组件 KAT 命令为
`python3 verification/reference-regression/test_cross_adapter_admission_kat.py`（1 项测试，通过）。
它使用手写合成水果记录调用现有 `_identity` 和 `inventory_report.report` 接口，确认转换侧身份没有与
清单准入关联，并检查回执的未配对/歧义状态。它不调用完整转换器/绑定器流水线，也不实现缺失桥接；
不证明跨适配器正向准入、引擎行为或套件覆盖。
## 原生保留消息观察

当前原生 transcript 转换按序保留每条提供的 `RETAIN` 记录为 `stored_messages`，包含规则 ID、事务 ID、阶段及原始消息十六进制字节。`actual_ordered_ids` 仍保持既有的仅按 ID 投影/判断。回调 `log` 记录仍单独置于 `callback_logs`；转换器不声称回调与保留通道等价。会验证十六进制记录格式，并保留空字节。这仅是 transcript 转换证据，不认证 producer，也不推断未记录的 Rust 侧行为。见 `verification/gaps/CRS-RETAINED-BYTES-001.zh-CN.md`。

此前披露的宽范围 discovery 中有三个失败，超出本专项检查范围。测试版本、测试名称、命令/环境限制及未知原因作为未解决验证问题记录在 `verification/gaps/CRS-RETAINED-BYTES-001.zh-CN.md` 中；这些失败不计入套件成绩，本次受限后续工作未重跑。

### 显式提供的可选保留消息标签

`convert_rust(raw, source, retained_messages=...)` 仅接受调用方明确提供的惰性数据记录序列（`stage_ordinal`、`position`、`phase="LOGGING"`、`rule_id`、非空 `label`）。它验证与 transcript ID 的位置完全对应（包括重复 ID），并经加载绑定与配对报告保留独立通道。省略参数表示不可用；提供 `[]` 表示明确观测到空序列（仅在 ID 列表为空时有效）。此通道不会从桥接输出、回调文本、规则消息或引擎执行推导字节，不证明真实性，也不改变仅按 ID 比较。KAT：在此目录运行 `python3 -m unittest test_producer_conversion test_paired_report`。

### 旧报告结构兼容性修正

最初的可选通道实现即使未显式提供保留消息观测，也会给报告观测添加默认键。修正后该路径精确保留原有观测键集合；只有 Rust 转换器收到显式观测参数时才输出保留消息键。独立静态计数确认两个指定模块共有 **11 + 20 = 31** 个测试方法；此前的 11 + 21 说法有误。23 个独立旧格式差分观测中，11 个出现了不应新增的键（并非行为/判断变化），12 个字节级相同。本修正会在通道不可用时移除这些键。历史 discovery 失败原因仍未知且未分类；未重跑，也不计套件成绩。

### Rust 保留消息桥接 KAT

`python3 -m unittest test_producer_conversion` 包含隔离集成 KAT：使用内部编写的仅水果标签 phase-1 规则和两个全新事务，运行已构建的 `modsec-unit-replay --stage --retain-v1` 可执行文件。其真实转录依次经过 `convert_rust` 和 `paired_report`；夹具断言实际存储消息字节、有序重复标签、存在但为空的标签向量与不可用标签的区别、事务内 ID 及未匹配时的空观测。测试不伪造 native 侧数据，报告中的配对比较仍为不可用。这是本地 producer/decoder/report 回归，不代表套件成绩或引擎兼容性结论。§6.4 受影响对象：验证工具 `modsec-unit-replay` stage producer；未新增或修改 unsafe。

### Native 保留水果报告收据

固定 native retained-fruit 转换路径会将实测加载输入字节、加载返回值、load-instance 标签及事务 ID 保留在每条配对报告观测中。这些只是生产器原始观测，不是清单身份或配置等价性证明。缺少独立绑定证据时，报告仍将实际比较标为不可用。集成 KAT 会断言这些字段经过转换和报告后仍被保留。

### 调用方提供的 Rust 加载与事务回执（合成数据消费者）

`bind_rust_receipt_bundle(rows, bundle)` 将调用方提供的
`modsec-rust-load-receipts-v1` 对象绑定到转换行：与每条 Rust 行完全匹配的 `source_identity`（路径、SHA-256 和源序号），一个精确加载输入（十六进制，`""`
表示明确为空；缺少字段则无效）、一个成功的加载实例，以及每个阶段序号对应且关联该实例的事务回执。
这些惰性提供值会保留在 Rust 转换行及 `paired_report` 中。这不是生产器输出，也不声称是测量结果。
除非独立清单声明、配置、启动观察及事务关联均通过验证，报告仍将比较标记为不可用。
旧格式行保持原有结构，绝不伪造回执。合成 KAT：在本目录运行
`python3 -m unittest test_producer_conversion test_paired_report`。

### 严格实测 Rust 回执绑定（可选）

`bind_measured_rust_receipts(rows, bundle, load_bytes)` 是可选的严格消费者：除旧回执结构外，还要求独立提供的精确 LOAD 字节，并要求每个回执事务 ID 与已解析的观察者 ID 一致。阶段序号须唯一对应；回执数组重排不影响结果。缺少观察者 ID、交换或重复 ID、阶段/加载脱离、字节缺失或不相等均拒绝。已存在的空字节与缺失字节不同。旧 `bind_rust_receipt_bundle` 仍仅表示调用方提供的关联，保持原行为，不会被静默升级。两个 API 均不认证 sidecar 来源，也不证明文件系统身份。固定 Rust smoke 命令及完整转换器/绑定器/报告 KAT 只使用仓库内合成 retained-fruit 输入和内存中的惰性回执变体：执行 `cargo build -p modsec-unit-replay --locked`，再于本目录执行 `python3 -m unittest test_producer_conversion test_paired_report`。不运行原生 runner、通用套件、策略、网络或干预。此检查不证明原生等价或广泛兼容性。

实际 producer smoke 命令为 `target/debug/modsec-unit-replay --stage --retain-v1 --load-receipts-v1 < verification/crs_offline/fixtures/retained-fruit/rust-input.txt`。它仅执行仓库内固定规则和两个合成 GET 阶段；消费者 KAT 还将实测行传给 `paired_report`，并在报告前拒绝交换的 ID。该 smoke 只证明本次运行产生了观察者 ID 和回执：ID 是进程内的，重复运行可能重用；sidecar 未经认证，也不证明文件系统身份或引擎兼容性。
# 普通请求构造的权威边界

检查挂载的 `/opt/owasp-crs-4.31.0` 导出时发现，其 `.github/workflows/test.yml`
声明 `GO_FTW_VERSION: '2.3.0'`，下载 `coreruleset/go-ftw` 发布包，并在三个回归目标中调用
`ftw check` 与 `ftw run`。其 `quantitative.yaml` 单独声明 2.5.0 并调用
`ftw quantitative`。该导出没有 `.git` 元数据，因此这些观察**不能**证明它就是
`af4996c059bb1bdfc269f685b5c816d33027f242`；该提交的工作流内容仍未经核实。同一导出中的
`tests/regression/requirements.txt` 固定 Python `ftw==1.3.0`，而 `CRS_Tests.py`
导入该包并使用 `TestRunner.run_stage`。这证明导出中存在单独的 Python harness，不能证明
CI 的 go-ftw 如何构造请求。工作流和 Python 入口均不能确定有效请求字节。

本地没有 go-ftw 2.3.0 可执行文件或版本匹配的实现源码。因此普通请求补全仍未解决：本适配器
不推断自动添加的头、`Content-Length` 行为，或方法与正文的序列化。它保留夹具中明确提供的值，
并区分字段缺失；但不把这些当作有效传输字段。实现有效请求语义至少需要：(1) 可在本地验证为
固定提交的 CRS 导出（或可信的固定版本工作流源码）；(2) go-ftw 2.3.0 实现源码或二进制及可信
来源/版本证据。Python ftw 1.3.0 不能替代该消费者。在此之前不物化默认值、不派发请求，也不进行
网络活动。

### 有界实际运行批次协调器

`actual_batch.py` 是 `original_stage_pair.py` 之上的独立协调器，只运行显式选择的 `(source_path, ordinal)`，不会隐式选择配置。批次报告固定清单字节 SHA-256，保留每行命令、标准输出/错误、退出码及完整子报告；重复选择、缺失/未解析身份、不完整报告、非零退出及任一 held 子结果都会使批次不完整。`--limit` 防止意外运行整个语料。`effective_host_claim` 恒为 false：所提供配置仅为配置来源记录，不证明宿主实际生效状态。

KAT：`python3 -m unittest discover -s verification/crs_offline -p 'test_actual_batch.py'`。调用需提供 JSON 选择数组和显式可执行文件/配置；参见 `python3 verification/crs_offline/actual_batch.py --help`。
