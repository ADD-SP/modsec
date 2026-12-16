# Verification expectation projection: missing and unassertable operator results

## Counterexamples and correction

The synthetic counterexamples are an otherwise valid operator observation with `ret` absent, explicitly `ret: null`, malformed `ret`, and a valid `ret: 1` paired with a valid successful adapter response. The inventory projection previously indexed `case["ret"]`, raising `KeyError` for absent expectations, and coerced expectation values with `bool(...)`, which could turn malformed values into a passing assertion. The replay projection now labels expectations as `missing`, `null`, `malformed`, or `declared`; only integer 0/1 is assertable. A measured actual remains present, but its assertion is not asserted when expectation or adapter status is unreliable. Adapter cause and raw stdout/stderr evidence remain recorded.

The replay path preserves a successful, typed observation independently from assertion eligibility. It does not convert missing or malformed expectation data to false. Existing identity, source digest, input conversion, framing, process status, operation admission, and decoder checks are unchanged.

## Regression evidence and limits

Run only explicitly synthetic KATs with decoder/build/worker boundaries replaced in memory before invocation. The intended component path is decoder-to-`_native_rows`, and `replay.main` in stream and batch modes through projection and paired report. No actual producer or broad discovery is run for this correction. The KAT command, revision, and outcome must be recorded by the author after execution. This is a verification-tool regression, not suite credit or engine compatibility evidence.

Unverified: actual producer behavior, external source inventories/corpora, full unit suite, live traffic, and unrelated replay projections. None is claimed or required by this scoped check.

## 中文说明

### 反例与修正

合成反例包括：有效操作符观测但缺少 `ret`、`ret: null`、格式错误的 `ret`，以及合法 `ret: 1` 与成功适配器响应。清单投影原先直接访问 `case["ret"]`，缺失时触发 `KeyError`；`bool(...)` 还会把格式错误值转换成真值并错误通过。现在回放投影明确区分 `missing`、`null`、`malformed` 和 `declared`，仅整数 0/1 可断言。即使预期不可断言，可靠实测仍保留；适配器或预期不可靠时断言不会通过，并保留错误原因及原始输出证据。

修正不改变身份、来源摘要、输入转换、帧格式、进程状态、操作准入或解码校验。

### 回归证据与局限

仅运行显式合成 KAT；在调用前于内存中替换解码器/构建/工作进程边界。目标路径是 decoder→`_native_rows`，以及 `replay.main` 的 stream、batch 两种模式，经投影生成配对报告。本修复不运行真实 producer 或广泛测试发现。这是验证工具回归，不代表测试套件信用或引擎兼容性证据。

未验证真实 producer、外部源清单/语料、完整单元套件、实时流量及无关回放投影；不对此作通过声明。
