# Rust 单元夹具回放

此测试专用工作区程序通过 `modsec::operators` 公共字节及数值操作符 API 执行
测试。`replay.py` 将跟踪的 v3.0.17 全部 operator 清单逐行或批量送入适配器，
并将对齐结果写入 `results/operators.jsonl`。每条记录保留清单 ID（类别/源文件/
序号）、原始输入、参数、原始预期、实际观察、断言结果及适配器错误。明确记录
不支持及无效数据；没有观察值的记录不会被算作通过，也不声称其行为兼容。

复现命令：

```sh
python3 verification/unit-replay/replay.py --mode batch \
  --output verification/unit-replay/results/operators.jsonl
python3 verification/unit-replay/replay.py --mode stream \
  --output /tmp/operators-stream.jsonl
```

输入协议为 `operator<TAB>input-hex<TAB>parameter-hex`。Rust 不接收预期值，不能
用预期伪造观察结果；原始清单 `../unit-inventory` 不作修改。本工具不声称运行了
上游 C++ 测试。超出已实现接口的操作符会逐条标记不支持。

## 线协议修复后续（T-104）

因审查意见 #113 / 6335963935 指出流式调用端 `.strip()` 会在校验前删除多余记录
及空白，先前 #113 的回放观察已作废。现两种模式均读取原始字节，并要求精确的
LF 终止记录：流式模式必须恰有一条输出记录；批量模式每个请求必须恰有一条记录。
CRLF、缺少 LF、额外空白/数据记录及数量不匹配均不能产生布尔观察。仅已知适配器
错误（含 `not_supported_operator`）保留原分类；未知或被空白改变的记录标记为
`malformed_adapter_output`。

干净重跑（上述流式命令及对应 `--mode batch`）两种模式各得到 3,955 行：98 条观察/
断言通过、3,857 条不支持，断言失败、无效数据及缺失结果均为零。两份 JSONL 按字节
一致（SHA-256：`fe356b6c513b73a2f037b497b2a2eaeef2f566f9a2bb1216f660c0e70db1ed16`）。
原始输出作为工件保留：`c0adfd47-84a2-49dd-a96b-003e7cb37573`（流式）及
`f73a8054-47c8-4495-b30c-e52bd90b080a`（批量）。旧流式/批量观察已被取代，不再作为
兼容性证据。不对不支持用例声称兼容，仍待独立确认。


## 验证操作符扩展（T-122）

当前支持集合新增 `validateByteRange`、`validateUrlEncoding` 和
`validateUtf8Encoding`，直接回放未修改的官方清单。此前分布为 3,955 条，
98 条有观察、3,857 条不支持。本次覆盖 54 条官方验证用例（8+14+32）；
其余不支持数为 3,803，实际得到 149 条布尔观察及 3 条普通无效参数结果。字节范围参数编译
错误作为普通分类错误保留，不误标为不支持或引擎差异。字节输入使用十六进制
线协议，不作文本转义。

已跟踪的 `results/operators.jsonl` 是当前批量回放结果，共 3,955 行（152 条已支持、
3,803 条不支持；149 条观察、144 条断言通过、5 条断言不符、3 条无效参数错误）。
五条不符为 UTF-8 原始夹具 #27–#31；原始 ID、字面源输入、预期值及观察结果见
[`VERIF-UTF8-FIXTURE-001`](../gaps/VERIF-UTF8-FIXTURE-001.md)。这仅表示夹具断言不符；
尚未与原生参考实现对照，不能据此认定引擎存在差异。上文 98 条及对应摘要为已被取代的
T-104 旧结果，并非当前结果。


### IP 匹配优先级后续

扩展前检查了不支持用例分布：`ipMatch` 是最大且存在公开 API 的家族（3,623 条）。
适配器现将原始官方字符串输入和参数交给 `IpMatch::parse` 与 `IpMatch::evaluate`；
非字符串输入另行分类，解析失败保留为 `invalid_ipmatch_parameter`。本次增加
新增 3,623 条受支持的 ipMatch 行，其中 3,622 条产生布尔观察，另有一条因畸形参数产生适配错误。
总支持数由 152 增至 3,775，包含 3,771 条布尔观察、3,766 条符合夹具断言及五条不符；仍有 180 条不支持。
这只是夹具比较，不代表与官方引擎兼容。适配器测试包含 IPv4/IPv6 正反例及畸形参数。

## 离线预备阶段 Engine 桥接（T-271 增量）

独立的 `--stage` 桥接加载一份给定规则文本，并通过公开
`Engine`/`Request` API 传递原始方法、URI、协议、有序头部字节对（包括重复名称和空值）及可选请求体。
输出真实加载诊断、请求头/请求体阶段结果及已存储规则 ID；桥接不评估夹具断言。已知答案测试覆盖水果 URI、颜色头及梨请求体的匹配，隔离的仅颜色请求、负例，以及有效但字段不完整的请求。畸形或不支持的帧、无效十六进制、缺失规则帧、缺少前置阶段的头部/请求体均导致进程非零退出，并抑制所有已排队事务；仅 stdout 错误文本不算成功。

仅运行合成桥接测试：`cargo test -p modsec-unit-replay --locked`。未执行任何语料事务。实测范围仅限这些手写公开 API 已知答案和 Rust 工作区测试；不包含语料回放、原生参考对照，也不构成兼容性声明。字节协议采用制表符分帧和十六进制载荷；任意二进制 YAML 标量适配及通用断言评估不在范围内。

## 短语与正则操作符适配

`containsWord` 与 `strmatch` 清单用例现分派至生产字节型
`StringOperator` 实现。Python 到二进制的测试使用普通水果字符串和标点，覆盖
正反词边界/子串控制，并检查空/缺失参数、输入与参数的畸形十六进制及未知操作符。
两种畸形十六进制均断言为 `invalid_hex`；缺失参数字段单独分类为字段数错误。
这些控制仅测试操作符真值：适配器不编码规则级否定，否定在引擎的操作符方法之上应用。
回放输出保留
每条记录的来源/序号，并区分预期值、实际观测、断言结果和适配器错误。符合执行条件
不等于已证明兼容；夹具断言结果也不等于官方实现对照。

字节适配器现通过生产 `PhraseMatcher`、`Regex` 和无条件实现分派
`pm`、`rx` 与 `unconditionalMatch`。短语操作数及输入保持字节语义；正则
操作数按生产 API 要求作为 UTF-8 模式处理。无效正则模式及编译/匹配错误
作为适配器错误保留，不计为断言失败。`pmFromFile` 在此适配器中仍明确
标记为不支持：清单操作数是夹具相对路径，适配器尚无安全的夹具根目录映射；
不会从工作目录随意读取。适配器 KAT 仅使用合成的 `apple`/`banana` 输入，
覆盖匹配与未匹配。这些观测不构成官方兼容性声明。

## 批处理失败时保留用例身份（T-473）

批处理进程失败或响应记录数量/框架异常时，仍为每个已选清单身份输出完整 JSONL 终态记录。部分或多余输出无法安全对齐，因此所有已派发身份均标记 `observation: null`、`assertion: not_asserted`，并分别使用 `adapter_process_error` 或 `adapter_cardinality_error`；不会把部分记录误配给用例。保留输入、预期值、来源/序号、返回码和 stderr。成功批处理保留正常观察值及逐条适配器错误；明确不支持的用例仍标记 `unsupported_operator`，而非观察结果。离线合成 KAT 覆盖输出过短/过多、带部分 stdout 的进程失败、成功空输出、正常记录及显式跳过。本次未执行语料回放。

## 字节转换边界

上游参考测试程序对 input（以及转换操作的 output）执行 `json2bin`，但直接赋值
operator `param`。原生 KAT 使用无害合成水果字符串证明：字面参数 `p\\x65ar`
不会匹配 `pear`；编码输入 `p\\x65ar` 转换为 `pear` 后会匹配参数 `pear`；同时包含
普通正例、反例及空值控制。没有十六进制前缀的畸形转义因上游 `sscanf` 目标变量未初始化，
仍属不确定行为。本测试不验证语料库，也不声称畸形转义行为有定义。字节约定修正前生成的
报告，仅当结论依赖有效 input/param 字节或相应操作符比较时失效；无关 fixture 身份、预期值
及独立原始观察不被追溯改变。依赖字节的证据应使用修正后的 producer 重跑。

### 显式源快照

操作符回放必须提供 `--source-snapshot FILE`。JSON 文档含 `sources` 数组；每项包含 `category`（`operators`）、精确 inventory `source` 路径、所给字节的 `sha256`、`bytes_base64` 及原始 `case`。源标识限制为单层 `operators/*.json` 相对路径，绝不据此打开文件。字节仅解码一次，并从同一内存数据计算哈希和解析；旧版 1 起始 ordinal（或明确命名的 original_ordinal_zero_based inventory 位置）必须对应完全相同的 inventory case 和所给 case。缺失、重复、陈旧、格式错误或摘要不匹配会产生终态 `source_snapshot_unavailable` 行；其他可靠行继续处理。快照仅证明所提供字节，不证明上游来源。本模式仅用于本地合成的无害标签，不支持任意程序选择或任意夹具路径读取。

## 转换字节证据（T-1073）

`replay_transformations.py` 现在对源夹具的原始文件字节计算 SHA-256，并与转换后输入摘要分开记录。即使输出缺失或不能用于断言，也保留实际输出字节。投影器对源输入和预期输出均使用上游 `unit_test.cc` 的 `json2bin` 转换验证，并要求十六进制为偶数长度且无空白等非规范字符。没有预期值时仍可记录测量值，但不声称相等；格式错误或含糊的预期值不可比较。合成 KAT 覆盖普通及转义小写水果、空字节、错误输出、过期/缺失摘要、格式错误预期和严格传输帧。此证据仅针对契约，不是语料重放、转换完整性覆盖或原生兼容性证明。

显式合成 KAT：`python3 -m unittest -v verification.unit-replay.test_replay.ExpectationTests.test_synthetic_main_projection_paired_report_both_modes` 将实际 `replay.main` 的流式和批处理输出送入配对报告，并在内存中替换 worker 调用。它验证有效类型化断言，以及缺失/null/无效期望时仍保留观测值。它不执行或验证真实 producer、worker 构建、进程行为或一般上游兼容性；不计套件通过。

### 预期可用性与实测值分离（T-1893）

回放将夹具断言与适配器可靠性分开。缺失、null、不支持类型及格式错误的
`ret` 均产生 `assertion=invalid_expectation` 和具体 `assertion_error`，不会
通过夹具断言；但不会覆盖 `adapter_error`，因此可靠的实测布尔值仍可用于配对报告。
适配器不可用或响应格式错误时，实际值仍不可比较。定向内存 KAT 使用罐装 worker
响应测试 stream 和 batch 的 `main` 路径，两侧使用相同惰性 mango 相等标签，并验证
通过 feeder 读取所给字节快照、核验原生输入转换、保留报告中的原始预期与断言状态，
并核对回放计数。它区分两侧断言同样无效时可靠但不同的布尔实际值，与缺失实际值
（不可用，不等于 `false`）。已有转换 KAT 另行确保空输出字节与缺失输出不同。此前把
无效预期当作适配器错误的配对统计应视为失效。本测试不使测得的适配器字节失效，也不
证明引擎兼容性；未运行 producer、语料或真实引擎。此验证工具 KAT 不计入测试套件或验收。
# 固定 retained-fruit 实测收据

新增显式模式 `--stage --retain-v1 --load-receipts-v1` 仅接受固定 retained-fruit 的 `RULES` 字节及其两个 GET 事务（`/fruit`、`/vegetable`）。在实际 `Engine.load` 调用处将输入字节与嵌入夹具逐字节核对；仅在该调用成功后记录实际消费的字节。stderr 的 `RUST_RECEIPTS_V1` 携带这些字节、一次成功的加载实例 ID、由相同字节派生的内联 profile 身份、实际事务公开 observer ID，以及事务持有的 `rule_engine_mode_setting` / `rule_engine_mode` 读回值。只有两个事务的读回值一致时才输出启动收据。报告适配器仅在调用者提供的 inventory 身份及 profile 声明一致时绑定这些证据；收据不声称外部文件读取，也不证明与另一引擎等价。stdout 及默认流/schema 不变。使用 `cargo build --locked -p modsec-unit-replay --bin modsec-unit-replay` 构建，再执行 `cd verification/crs_offline && python3 -m unittest test_engine_stage_kat.StageKatTests.test_real_rust_producer_to_paired_report test_producer_conversion.ProducerConversionTests.test_rust_startup_receipt_is_measured_and_fail_closed`。这是本地合成控制，不构成套件成绩。

### 固定文本转换的实际字节分派

`transform-<name><TAB><input-hex>` 组件适配器现也分派 Rust 公共
`base64Encode` 与 `hexDecode` 转换，并以小写十六进制返回实际输出字节；输入框架错误与
不支持的名称仍分别报告。定向 Rust KAT 检查惰性 `apple` 文本的双向转换、空输入/输出、
不支持的分派及格式错误的十六进制。仅运行目标：
`cargo test --locked -p modsec-unit-replay --bin modsec-unit-replay`。
这是组件已知答案测试，不是官方清单回放或引擎兼容性结论。
