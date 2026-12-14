# modsec

一个以 Rust 原生实现、目标兼容 ModSecurity v3.0.17 与 OWASP CRS 的规则引擎，仍在积极开发中。本仓库还包含 `verification/official` 下的**离线官方测试适配器**。适配器保留测试输入和断言元数据并收集观测结果；它本身不构成兼容性结论，也不表示官方测试集已全部通过。

英文文档：[README.md](README.md)。

## 入口

| 入口 | 用途 |
| --- | --- |
| `verification/official/src/main.rs`（`official-adapter`） | 导入单元/回归 JSON 为 JSONL，并将参考端/候选端观测写入断言台账。 |
| `src/candidate_unit.rs`（独立临时程序） | 直接调用候选引擎公开的操作符/转换 API；不链接到生产 workspace。 |
| `src/candidate_regression.rs`（临时程序） | 候选事务生命周期合成自测，不是官方语料运行器。 |
| `unit_reference.cpp` | 通过已安装的 ModSecurity 编译的持久参考端单元测试执行器。 |
| `src/header_reference.cpp` | 仅供合成自测使用的参考端事务/请求头探针。 |
| `scripts/run-reference-unit REPOSITORY_ROOT` | 编译参考执行器、导入并执行语言单元测试语料。 |
| `scripts/run-reference-header-selftest REPOSITORY_ROOT` | 编译并执行合成参考端接受/拒绝/错误检查。 |
| `scripts/run-candidate-unit ENGINE_WORKSPACE OFFICIAL_TEST_ROOT` | 在仓库外构建候选适配器并执行全部发现的操作符/转换记录。 |
| `scripts/run-candidate-regression-selftest ENGINE_WORKSPACE` | 仅执行候选端合成集成断言。 |

脚本可从任意当前目录调用，会根据自身路径定位仓库。也可单独执行导入器：`cargo run --locked --manifest-path verification/official/Cargo.toml -- --unit PATH...`、`--regression PATH...`，或将 JSONL 管道输入 `--ingest`。`--unit` 递归导入 JSON 文件。官方语言测试位于 `/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/{operators,transformations}`；另一个独立目录 `/opt/modsecurity-3.0.17/test/test-cases/unit` 也存在。回归夹具位于 `test/test-cases/regression`。

## 复现与安全边界

### 参考端单元观测协议

参考端单元 TSV 响应必须恰含三个字段。`ret` 只能为 `error`、`1` 或 `0`；字节字段接受表示空值的 `-` 或偶数长度十六进制。成功响应以 `status: "observed"` 写入，包括结果为 false（`0`）的情况。格式或编码错误标记为 `protocol_error`，诊断中保留原始响应；不能当作成功观测。

参考端语言单元测试复现（会执行官方测试输入）：

```sh
verification/official/scripts/run-reference-unit "$PWD"
```

仅合成自测：

```sh
verification/official/scripts/run-reference-header-selftest "$PWD"
verification/official/scripts/run-candidate-regression-selftest /tmp/engine
```

### 参考端请求头 JSONL 适配器约定（仅合成测试）

编译后的参考端请求头运行器与 JSONL 适配器使用**不同协议**：每个 TSV 行依次包含十六进制编码的规则、URI、方法、版本，随后是零个或多个 `hex-name:hex-value` 请求头。适配器把每行一个 JSON 对象转换为该协议；不会把 JSONL 直接传给 C++ 进程。

可接受输入为一个 JSON 对象，包含非空且不含 NUL 的字符串 `id`、字符串 `rules`，以及恰好含一个对象的 `transactions` 数组。该对象必须显式包含非空字符串 `uri`、`method`、`version`，以及由双字符串对组成的 `request_headers` 数组。字段名大小写敏感且必须完全一致。可选 envelope 字段为 `v`、`original`、`ledger`、`reference`；这些字段及其他已接受输入成员均予保留。原始输入行以 `raw_jsonl` 原样保留；请求头顺序及重复项也保留。

有效的最小行（字段大小写敏感）：`{"id":"control","rules":"SecRuleEngine On","transactions":[{"uri":"/","method":"GET","version":"1.1","request_headers":[]}]}`。格式错误示例：`{"id":4,...}` 分类为 `invalid_case`（ID 必须是字符串）；`{"id":"x","rules":"","transactions":[{"uri":"/","method":"GET","version":"1.1"}]}` 分类为 `invalid_case`（必须显式提供 headers）；`{not-json` 分类为 `invalid_json`。

格式错误的 JSON 分类为 `invalid_json`；缺少必需字段、格式错误或类型不符分类为 `invalid_case`。结构有效但超出运行器可表示子集的记录分类为 `unsupported`（原因写入 `record.reference.errors`），而非 invalid；例如事务数不为一、未知 envelope/事务字段或规则超出支持的请求头/执行阶段语法。参考端结果写入 `record.reference`，外层 `id` 复制输入 ID。`observed` 仅表示获得了观测，不代表预期断言通过。成功事务映射为 `http_status`（无干预时为字符串 `"0"`），干预状态例如字符串 `"403"`；这不代表完整回归语义。

候选端回归路径有意采用不同处理：`--candidate-regression` 当前返回 `unsupported_transport`，因为候选运行器需要 JSONL，而参考执行器使用 TSV。这是传输限制，不表示候选引擎拒绝该用例。不要与 `run-candidate-regression-selftest` 混淆；后者直接测试另一个独立的合成候选运行器。

从仓库根目录运行已实际测试的参考端请求头自测：

```sh
verification/official/scripts/run-reference-header-selftest /workspace
```

其合成用例 ID 精确为 `accept`、`reject`、`bad-rule`：预期依次为 `ok` 且无干预、`ok` 且干预状态 403、以及规则拒绝时的 `error`。JSONL 适配器批次还核对 ID `control`、`deny`、`multi`、`endpoint`、`body`、`response`、`later-phase`、`wait`、`header-type`、`missing`、无 ID 的格式错误 JSON、数字 ID `4` 和 `tail`；预期分类依次涵盖 observed/HTTP 0、observed/HTTP 403、不可表示记录的 unsupported、格式错误字段的 invalid_case、格式错误 JSON 的 invalid_json，以及恢复后的 tail 为 observed。候选传输记录为 `unsupported_transport`。以上仅为合成协议检查，不是官方语料示例或范围声明。

候选端语言语料流程（读取测试语料，不会修改）：

```sh
verification/official/scripts/run-candidate-unit /tmp/engine /opt/modsecurity-3.0.17/test/test-cases
```

设置 `OUTPUT_DIRECTORY=/tmp/results` 可保留 JSONL 中间文件；默认临时文件会清理。候选程序在临时目录构建，独立锁文件为 `candidate-unit.Cargo.lock`。参考端 C++ 夹具的独立编译命令见 `docs/harness-inventory.md`；按需链接 `/usr/local` 安装的 ModSecurity，以及系统 PCRE2、YAJL、XML2、MaxMindDB、fuzzy 库。

不得将工具指向外部服务或发送流量。参考运行器只接受本地 JSONL/标准输入。不得修改上游测试输入或预期值。候选适配器不支持或依赖资源的操作，以及无法观测的断言字段，必须保持 `pending`；产生观测仅表示适配器返回了数据。导入不等于执行回归测试，也不意味着已完成参考端/候选端对照。合成夹具与官方用例严格区分。

## 限制与状态

适配器保留原始文件引用、有序 JSON 成员、按字节解码的单元输入、预期断言及来源信息。断言结果按端和断言分别记录，不折叠为单一用例通过/失败。仅内部断言、不支持、缺失或未观测事实须保持待定或明确分类。目前尚未具备完整回归执行、独立审查的差异结论、CRS 覆盖、随机语法测试或最终兼容性证据。源码清单、已知未支持观测、依赖证据和复现说明见 [`verification/official/docs/harness-inventory.md`](verification/official/docs/harness-inventory.md)。

适配器 Cargo 包为私有包（`publish = false`），已提交锁文件固定工具依赖。crate 发布时间核查和 audit/deny 结果的适用范围及日期见清单；这些结果不涵盖未来任意锁文件更新。

依赖修正：候选运行器锁文件现固定为符合资格的 `getrandom 0.4.3`；此前的 `0.4.4` 在引入时仅发布 163.81 小时，不符合 §6.3，不能视为豁免。范围和详情见清单。


候选回归自测覆盖真实引擎成功阶段、多事务关联及真实事务阶段失败。公开测试扩展在 RequestBody 阶段执行动作并返回普通错误，此前 RequestHeaders 阶段已产生日志；测试核对保留的服务器日志、精确阶段序列/数量、execution-error 状态、失败阶段错误以及后续阶段缺失。可运行 `verification/official/scripts/run-candidate-regression-selftest /tmp/engine` 复现；脚本会构建并测试隔离运行器，且检查合成 JSONL 集成夹具。此良性合成用例仅证明适配器行为，不是官方语料或兼容性证据。

断言摄取仅在状态为 `observed` 或 `partial` 时赋予通过/失败。其他状态保留原始证据，并以状态专属原因将断言标为待定。缺失预期保持待定；布尔型 `ret` 观测仅与精确的整数 0 或 1 比较。定向 Rust 测试使用本地合成 JSON，不执行官方测试或语料。

对于成功观测到的转换函数（`tfn`）记录，保留原始生产者给出的布尔型 `ret`，但该侧的 `ret` 断言标记为 `not_applicable`，并说明原因：上游转换测试断言转换后的输出，而不断言返回值。输出断言则独立地与原始解码预期字节比较；`observed` 表示已取得观测，断言 `pass` 表示该项断言结果。每侧断言计数均从该记录自身的断言向量重新计算，跨端 `compatibility` 字段仍为 `pending`——这些状态不授予兼容性认可。早期适配器行为可能会将转换函数返回值与夹具 `ret` 比较，或未明确表达断言/计数语义；操作符断言仍直接比较，输出断言仍按字节比较。不支持的操作、格式错误或缺失的观测以及不可观测字段均不会被静默视为通过。夹具预期值与原始生产者观测分别保留。合成检查仅测试此契约，不构成正式兼容性认可。
