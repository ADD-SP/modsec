# ModSecurity regression fixture adapter

## English

`adapt.py` is the first, intentionally staged part of the §5.2 adapter. It extracts
all case inputs and upstream `expected` assertions from unmodified upstream
regression JSON files into JSON Lines records. It computes a source-file SHA-256
and stable `filename:index` case identifiers. It rejects malformed case shapes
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
Fixtures are consumed from the local reference checkout; no network traffic is
sent. Run the adapter's tests with:

```sh
python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'
```

## 中文

`adapt.py` 是 §5.2 适配器的第一阶段。它从未经修改的上游回归 JSON 文件提取
每个用例的输入和原始 `expected` 断言，输出 JSON Lines 记录，并计算源文件
SHA-256 与稳定的 `文件名:序号` 用例标识。用例结构无效或缺少预期时会报错，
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
读取，不发送网络流量。运行适配器测试：

```sh
python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'
```
