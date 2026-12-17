# 原生参考值运行器

每条 JSONL 回放记录在顶层及 `identity` 中均携带 `source`、`category`、从零开始的 `ordinal` 和 `source_sha256`。摘要是 JSON 解码前、读取 fixture 文件原始字节所得的 SHA-256，并非从解析后的用例重建。因此不同文件中重名用例和重叠序号仍可区分。即使构建或运行失败，输出行仍保留相同的 producer 时身份。合成调用 `replay_cases` 时应提供 group 的第四项（来源摘要）；省略时明确为 `null`，绝不视为已证明身份。这只是 producer 侧证明，不验证下游当前 inventory，也不声称结果已成对或可比较。

此适配器直接调用未修改的 ModSecurity 3.0.17 安装库，不调用本仓库的 Rust 实现，也不接收期望值字段。输入使用十六进制字节字段，输出为原生库计算的实际值和匹配结果。

原生操作符工厂使用不带规则语法 `@` 前缀的名称：应为 `rx`，而不是 `@rx`。未知名称返回 `ERROR` 行，不会终止后续输入。运行 `python3 verification/unit-inventory/run_reference.py` 会检查转换、contains、rx 匹配与不匹配、无效 `@rx` 以及控制字节往返。期望值仅用于断言，绝不会替代运行器输出。

上游 harness 契约可直接在固定源码 `/opt/modsecurity-3.0.17/test/unit/unit.cc` 核实：`OperatorTest::eval` 第 103–124 行仅在请求 capture 时创建 action，执行求值，初始化默认 `UnitTestResult`，并仅在请求 capture 且 TX:0 存在时复制到 `result.output`。第 130–139 行的 `check` 在请求 capture 或预期 output 非空时比较输出。回放器遵循该 projection 契约，记录原生实际输出而不代入预期值。原生调用器建立相同类型 context 和 transaction，构造 `RuleWithActions`、`RuleMessage`、求值并读取 TX:0。旧的 `rx/(foo)(bar)/foobar` 探测虽返回 MATCH，但输出 `foobar` 与输入相同，无法区分来源。

合成 producer KAT 另以 `(pear)` 匹配 `ripe pear` 和 `ripe apple`，并分别请求和省略 capture。实测 verdict 为 MATCH/MATCH/NO_MATCH；仅匹配且请求 capture 的 TX:0 为 `pear`，另外两项为空。这将实际观测到的 subgroup 与完整输入（`ripe pear`）、match 返回值及省略 capture 区分开。该证据仅确立直接 operator producer 的结果，不代表所有 capture 或完整规则引擎行为。断言依据 producer 实际输出，并非从正则表达式推断预期值。

官方回归测试可在 `/opt/modsecurity-3.0.17` 运行 `make check`。fixture 清单用 `python3 verification/unit-inventory/extract.py` 查看。仅使用本地合成输入，不向网络发送流量；适配器不修改或插桩官方安装。

回放器在 JSON 解码后，对 fixture `input` 和 `output` 按上游 `unit_test.cc::json2bin` 语义转换：先转文本 `\xHH`，再转 `\uHHHH`，后者取低字节，字符匹配沿用上游 ASCII 字母数字规则。fixture 原文件及用例标识保持不变。畸形匹配中没有十六进制前缀时，上游 `sscanf` 的目标值未初始化，结果不确定；适配器保留原文本而不伪造答案。

当前固定 v3.0.17 fixture 全量回放执行 4,336 条：4,322 条比较通过，14 条与 fixture 预期不符，其中 13 条转换（`phpArgsNames` 11 条、`cssDecode` 1 条、`escapeSeqDecode` 1 条）及 1 条 `validateByteRange` 操作符。它们并非解码器未决用例：每条上游 `sscanf` 转换均有十六进制前缀，适配器复现上游低字节结果。JSONL 保留未修改的 fixture 预期和参考实现实际字节。这是观测到的参考实现与 fixture 预期差异，不以预期值替代实际值。`pmFromFile` 的四条不符源于适配器工作目录错误：上游从 `/opt/modsecurity-3.0.17/test` 解析相对资源。现已在该目录运行原生 runner，并增加资源存在、不存在及空格分隔匹配的已知答案断言。`validateByteRange` 差异为 `operators/validateByteRange.json` ordinal 3 输入 NUL、参数 `xxx`，fixture 期望 false，而 v3.0.17 实测为 true，作为真实参考差异保留。JSONL 输出逐条保存 fixture、期望字段和实际结果；运行脚本并捕获 stdout 可复现。这不是官方 `make check`。

## 上游测试运行（工作目录敏感）

此前称从项目根目录运行 `make check` 即为权威结果，并不足以判定 fixture
runner 的结果：独立的 `test/unit_tests` 必须在
`/opt/modsecurity-3.0.17/test` 运行，该目录下才有相对路径
`test-cases/...`。上游 `test/Makefile.am` 显示 `unit_tests` 由
`unit/unit.cc`、`unit/unit_test.cc`、`common/custom_debug_log.cc` 构建并链接
`-lmodsecurity`；`unit/unit_test.cc` 加载这些相对路径。通过
`pkg-config --modversion modsecurity` 确认安装参考版本为 3.0.17（应使用
`modsecurity`，不是 `libmodsecurity`）。

命令：`(cd /opt/modsecurity-3.0.17/test && ./unit_tests)`。共执行 4,336 项，
退出码 11，报告 11 项失败，全部位于
`test-cases/secrules-language-tests/transformations/phpArgsNames.json`。
因此此前在根目录得到的零测试结果不能作为上游证据。下方逐行对照将
harness 的 11 个 `phpArgsNames` 失败精确对应到回放 ordinal 2–12；另三条
回放差异（`cssDecode` ordinal 3、`escapeSeqDecode` ordinal 5、`validateByteRange`
ordinal 3）不在这 11 项内。此结论仅逐例覆盖所报告的 14 项，不证明更广泛的
上游一致性。可用上述命令复现完整输出。

## 逐行差异对照

完整回放输出应重定向到文件，并从 JSONL 中筛选非 `pass` 行，避免终端截断（运行器本身仍成功退出）：

```sh
python3 verification/unit-inventory/run_reference.py > /tmp/reference.jsonl
python3 - <<'PY'
import json
for line in open('/tmp/reference.jsonl'):
    try: row = json.loads(line)
    except json.JSONDecodeError: continue
    if row.get('status') != 'pass':
        print(row['source'], row['ordinal'], row.get('actual'))
PY
```

14 条回放差异为 `phpArgsNames.json` ordinal 2–12（11 条）、`cssDecode.json` ordinal 3、`escapeSeqDecode.json` ordinal 5，以及 `validateByteRange.json` ordinal 3。从 `/opt/modsecurity-3.0.17/test` 运行原始 harness 得到的 11 个失败全部来自 `phpArgsNames.json`，其 fixture ordinal 集合恰为 2–12，与这 11 条回放记录完全相同。因此这 11 条 PHP 名称差异不是回放器额外引入的偏差。其余三条是回放与 fixture 预期不一致，未包含在 harness 的 11 个失败内。原生回放实际值、fixture 预期及原 harness 输出分别保留；未修改 fixture 或预期。此对照不支持修改运行器：PHP 名称行与上游 harness 失败集合一致；其余三条为原生结果与 fixture 预期的观测差异，不应通过替换预期“修复”。

## 报告行完整性与范围限制

配对转换 KAT 还将真实 `replay_entry` 响应组合到 `paired_report.report`：
测试在临时目录中自行写入水果 JSON fixture，`replay_entry` 独立读取并提供
来源摘要；测试原样保留其响应，并分别声明身份和摘要。内存小写 feeder
观测到 `apple`；即使 fixture 未声明预期，报告仍将实测输出保留为可比较，
而缺失 Rust 同伴会使配对状态不可用。另一个负向 KAT 保留不可读取来源的
缺失摘要，确认不能将声明摘要提升为来源认证。这些只是数据型合成检查，
不代表生产者等价或语料结果。

命令行工具会先运行已知答案（KAT）预检，再回放语料。若 KAT 启动或断言失败，将阻止回放，并为每个已声明的受支持输入输出 unreliable-not-run 行（不支持的类型保留其自身状态）；不会将预检失败报告为语料比较结果。构建失败也采用相同处理。这些失败路径保留测试输入身份及预期状态。

回放报告对每个声明的 fixture 输入保留一行，以来源和从零开始的序号标识，也包括不支持的输入类型。`expectation_state` 独立区分 `missing`、`indeterminate`（操作符 `ret: null`）和 `declared`；`expected` 绝不作为观测值。`raw_observation` 保留原生响应行，`actual` 与其相同，是原始协议观测，不是推断或归一化结果。支持的请求若无法启动、解码或可靠分帧，状态为 `unreliable-not-run`，不得计为差异或通过。响应缺失/多余会使受影响批次行失效，原生 `ERROR` 也保持不可靠。Capture 仍明确不支持。导入 `run_reference.py` 不会构建或执行原生运行器；调用其 CLI 才会。

上文已发布的全量回放及上游 harness 计数描述的是先前运行，属于历史证据，并非修订后的行完整性处理验证。保留原始产物；若无法确认响应与行的关联/数量，则相关行应视为不可靠；依赖该证据时须用当前适配器重跑。当前验证仅使用模拟的合成 A/B 标签及 smoke 已知答案输入，不读取或回放语料。模拟测试覆盖身份、未知类型、响应缺失/多余/格式错误/错误、启动失败及独立期望状态；不据此声称有更广泛的语料结果。

每条回放记录还保留完整原始 case 对象、source/ordinal/name 身份、`input_state`、精确有效输入字节的小写十六进制表示，以及转换标识 `upstream-json2bin-v1`。缺失文本输入与显式空文本的状态不同；两者仍映射为空输入字节。缺失 `param` 尚无已确立的参照映射，因此保留为 `unsupported-param` 且不派发；显式空 `param` 会派发。已派发行的 `raw_param_hex` 记录源 UTF-8/surrogateescape 字节，`effective_param_hex` 记录经 `upstream_json2bin` 后实际发给 harness 的字节。合成 `p\\x65ar` KAT 验证转换为 `pear`；格式异常转换标记仍遵循文档所述上游不确定性。只有 category/type 一致（`operators`/`op`、`transformations`/`tfn`）才派发；矛盾或格式错误的 case 保留为未派发行，不影响后续 case。Capture 必须是 JSON 布尔值：缺失、false、true 分别记录；字符串等值视为无效，绝不按真值转换。未知 case 键继续列为未解决字段，不推断其语义。Verdict 比较与 capture payload 是不同观测；请求 capture 仍标记 `unsupported-capture`，不算通过。

## 合成字节约定 KAT

冒烟测试用水果字符串区分参数和输入处理：字面参数 `p\\x65ar` 与 `pear`
不匹配；输入 `p\\x65ar` 会转换为 `pear`，并与参数 `pear` 匹配。另分别断言普通
正例、反例和空值。此检查仅覆盖普通 `contains` 行为；不证明畸形 `sscanf` 转换语义
或语料库行为。

## 绑定来源的配对投影

对调用方提供的源夹具，先运行 `python3 verification/unit-inventory/extract.py FIXTURE_ROOT --output /tmp/unit-discovery`
生成发现账本，再投影已准备的 native 与 Rust producer JSON 文件（每个文件包含 side/producer/source_sha256/rows 对象）：

```sh
python3 verification/unit-inventory/paired_report.py /tmp/unit-discovery/discovery.json native.json rust.json
```

每条 producer 记录必须以类别、相对路径、ordinal 和源文件精确摘要绑定发现记录；记录的转换证据也必须有效，operator 有效字节还必须提供 SHA-256。缺失、不支持、格式错误、重复或过期证据均不可比较。实际观测与夹具断言分开比较，即使双方断言都失败也如此。该命令只转换并校验已准备记录，不会启动或认证 producer 二进制。使用调用方合成夹具进行一致性检查，不运行官方语料库。

### 关联原生观测

原生运行器协议为每个请求绑定显式十六进制请求 ID 和精确输入字节。响应在观测判定与原始载荷之前回显二者。Python 重放仅在 ID 和输入回显与所选请求一致时接受观测；响应数量缺失、回显重排或改变均视为不可靠，不按位置对齐。`run_kats()` 是显式的五例合成冒烟检查（contains 正例、反例及空参数；lowercase 普通及空输入），不是夹具发现命令。

使用快照的 replay 调用点必须传入精确捕获字节、其 SHA-256 及每个原始零基源位置。Replay 将该位置保留为 `source_position`/`ordinal`，并另行给出一基 legacy UNIT 值 `legacy_ordinal`，标记 `identity_version: legacy-unit-v1`；不会压缩位置。缺少快照字节的稀疏位置会被拒绝。既有紧凑 legacy 输入仍保留原 `ordinal`，并额外提供明确的 legacy 映射。
