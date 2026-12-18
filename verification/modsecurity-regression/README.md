# ModSecurity regression fixture adapter

## English

Actual partial-observable two-engine runs are now available via [PAIRED.md](PAIRED.md)
([Chinese](PAIRED.zh-CN.md)); the Rust-only path below remains available.

A working opt-in public Engine executor now consumes these staged records; see
[EXECUTION.md](EXECUTION.md) for reproduction, real assertion outcomes and holds.
The staging-only statements below describe `adapt.py`, not that executor.

`adapt.py` is the first, intentionally staged part of the §5.2 adapter. It extracts
all case inputs and upstream `expected` assertions from unmodified upstream
regression JSON files into JSON Lines records. It computes a source-file SHA-256
and stable `relative/path.json#ordinal` case identifiers. Each record retains
the original source-file SHA-256, ordinal, complete source case metadata, input,
and expected assertion. Labels are descriptive only and never used for joins.
Correlate records using `(case_id, source_sha256)`; the path and ordinal identify
a case within an inventory, while the hash detects changed source bytes. It rejects malformed case shapes
and missing expectations instead of silently dropping or weakening them.

Example against the pinned local v3.0.17 checkout:

```sh
python3 verification/modsecurity-regression/adapt.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression/action-block.json \
  --output /tmp/action-block.jsonl
```

The output explicitly marks `actual.status=not_run` and `assertion=not_run`.
This stage does **not** execute either implementation and is not evidence of
behavioral compatibility. A public-API executor must populate actual outcomes
and normalized §5.3 observations without modifying official inputs/assertions.
The upstream harness inventory also includes separate unit and SecLang suites;
this adapter is limited to regression JSON and does not claim those suites.
File-level failures (read or malformed JSON) are reported to stderr and make
the CLI exit nonzero. `--inventory inventory.json` additionally writes a
structured per-file summary with original, supported, failed and unresolved
counts; unresolved denominators are JSON `null`, never silently zero. Empty
arrays have status `empty` and a known denominator of zero. Malformed JSON and
read errors have distinct statuses. Case-shape failures retain valid sibling
records: supported plus failed equals original, and failures retain a
one-based ordinal and reason. The additive `input_presence` map distinguishes
an absent projected field from a present explicit JSON null; legacy `input`,
`expected`, `metadata`, `actual`, and `assertion` fields remain unchanged.
Each ID uses a path relative to the
explicit `--root` inventory root (default: the current working directory) plus
the one-based case ordinal. Use the same root for every invocation whose IDs
must be correlated; adding or removing fixtures does not change an existing
ID. Inputs outside the selected root are file-level failures. Fixtures are consumed from the
local reference checkout; no network traffic is sent. Run the adapter's tests with:

```sh
python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'
```

### Header projection boundary

The upstream consumer is `test/regression/regression_test.cc`:
`update_request_from_yajl_node` obtains `request.headers`, and
`yajl_array_to_map` iterates YAJL object members into an ordered vector of
string pairs. `test/regression/regression.cc` adds those pairs to the
transaction in vector order. The source fixture shape is a JSON object, not a
pair array. The adapter now captures JSON object pairs before dict conversion
and projects only `request.headers` to ordered `[name, value]` pairs. Duplicate
names and name/value bytes survive; duplicate keys elsewhere and non-string
header members fail explicitly. Synthetic tests do not load or execute any
fixture or policy. Successful parse/projection means only `supported`;
`expected` remains unevaluated and `actual.status=not_run` plus
`assertion=not_run` distinguish the lack of engine observations. The staging adapter itself does not invoke the Rust replay protocol or public
Engine; `execute.py` provides that separate connection. Staging alone makes
no engine acceptance or compatibility claim.

Source inspection used `/opt/modsecurity-v3.0.17.tar.gz` with SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50` (the
Appendix A pin), `sha256sum`, and `tar -xOf` on the two public regression C++
files followed by source-only `grep`/`sed`. No upstream case files were
opened.

## 中文

现已有可选的公开 Engine 执行器消费这些记录；复现、真实断言结果及 held 范围
见 [EXECUTION.md](EXECUTION.md)。以下仅暂存说明针对 `adapt.py`，不针对执行器。

`adapt.py` 是 §5.2 适配器的第一阶段。它从未经修改的上游回归 JSON 文件提取
每个用例的输入和原始 `expected` 断言，输出 JSON Lines 记录，并计算源文件
SHA-256 与稳定的 `相对路径.json#序号` 用例标识。记录保留源哈希、序号、完整
用例元数据、输入和预期断言；标签仅作描述，不用于关联。使用 `(case_id,
source_sha256)` 关联记录：路径和序号定位清单中的用例，哈希用于发现源字节变化。
用例结构无效或缺少预期时会报错，
不会静默跳过或削弱断言。

针对本地固定 v3.0.17 源码的示例：

```sh
python3 verification/modsecurity-regression/adapt.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression/action-block.json \
  --output /tmp/action-block.jsonl
```

输出会明确标记 `actual.status=not_run` 和 `assertion=not_run`。此阶段**不会执行
任一实现**，因此不能作为行为兼容证据。后续须由公共 API 执行器填入实际结果和
§5.3 规范化观测，且不得修改官方输入或断言。上游测试清单还包括独立的单元及
SecLang 测试；本适配器仅处理回归 JSON，不声称覆盖这些套件。用例从本地参考源码
读取，不发送网络流量。文件读取或畸形 JSON 属于文件级失败，CLI 写入 stderr 并返回非零。
`--inventory inventory.json` 另写逐文件结构化汇总，包含 original、supported、failed
和 unresolved 计数；未解析的分母使用 JSON `null`，不会伪装为零。空数组状态为
`empty` 且总数确定为零。畸形 JSON 与读取错误状态不同。用例结构失败会保留同文件
有效兄弟记录：supported 加 failed 等于 original，并保留一基序号及原因。新增
`input_presence` 可区分投影字段缺失与显式 JSON null；原有 `input`、`expected`、
`metadata`、`actual` 和 `assertion` 格式不变。用例 ID 使用显式 `--root` 清单根目录
（默认为当前工作目录）下的相对路径和从 1 开始的用例序号。需要跨调用关联 ID
时必须使用相同根目录；增删夹具不会改变已有 ID。根目录之外的输入属于文件级失败。
运行适配器测试：

```sh
python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'
```

### 请求头投影边界

上游消费者位于 `test/regression/regression_test.cc`：
`update_request_from_yajl_node` 获取 `request.headers`，`yajl_array_to_map`
按 YAJL 对象成员顺序转换为字符串键值对向量；`test/regression/regression.cc`
按向量顺序向事务添加键值对。原始夹具结构是 JSON 对象而非键值对数组。适配器现在
在转换为字典前捕获 JSON 对象成员，并仅将 `request.headers` 投影为有序的
`[名称, 值]` 对。重复名称及名称/值字节均保留；其他位置的重复键和非字符串请求头
成员会明确拒绝。合成测试不加载或执行任何夹具或策略。解析/投影成功只表示
`supported`；`expected` 不求值，`actual.status=not_run` 和 `assertion=not_run`
明确表示没有引擎观测。该 staging 适配器自身不调用 Rust replay 协议或公开 Engine；独立的
`execute.py` 提供连接。仅暂存仍不声称引擎接受或行为兼容。

源码检查使用 `/opt/modsecurity-v3.0.17.tar.gz`，SHA-256 为
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`
（附录 A 固定摘要）、`sha256sum`，以及对两个公开回归 C++ 源文件执行
`tar -xOf` 后再用 `grep`/`sed` 检查源码。未打开任何上游用例文件。
