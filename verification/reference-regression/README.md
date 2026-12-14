# Native reference transaction probe

`run_fixture.py` uses Python's standard-library JSON decoder on an unmodified
ModSecurity regression fixture and sends a length-delimited-by-line hex frame
through stdin to the C++ public-API runner. Hex framing preserves arbitrary
UTF-8 byte sequences (including tabs/newlines) without shell interpolation.
The runner loads the record's actual rules and executes its request locally;
there is no listener or network traffic.

The adapter frames the request as method, URI, and HTTP version (`1.1`); the native call follows `processURI(uri, method, version)`. This order is checked with compiled public-API predicates for POST versus GET and the protocol version. The upstream v3.0.17 implementation confirms that signature and stores the second argument as `REQUEST_METHOD`. The adapter passes request and response headers, the fixture response status (default 200 only when absent), and string-array body chunks to
the native public API. It records the return code and intervention (presence,
status, and URL) after request headers, request body when supplied, response
headers, and response body. Fixture `http_code` is compared with the last
observed intervention (or 200 when none occurred); stage observations are
printed for diagnosis. Unsupported shapes and malformed runner output fail
closed. The first regression record in
`action-block.json` is intentionally a parser-error case, so the second record
is used to exercise successful loading, transactions, and the fixture's
`http_code` assertion:

```sh
g++ -std=c++17 smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner
python3 run_fixture.py /opt/modsecurity-3.0.17/test/test-cases/regression/action-block.json 1
```

Expected: `HTTP 400 matches fixture expectation` with the real stage trace.
Run automated known-answer, discriminating expected-status mismatch, and
malformed-input checks with `python3 -m unittest verification/reference-regression/test_runner.py`.
This is a local fixture-only harness, not coverage of the full regression
corpus. It does not yet normalize/assert every observable, include response
status from fixture data, or assert full logs/captures/collections. No live
target is contacted.

For a source-indexed corpus replay, run `python3
verification/reference-regression/run_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression`.
It emits one JSONL record per source case plus a final denominator summary.
Each record retains the decoded original case and successful native
observations. Unsupported adapter shapes are `unhandled`; rejected rules,
runner errors and expectation mismatches are `failure`. Relative rule includes
resolve with the source fixture directory as process working directory. The
summary is a replay count, not a pass rate: only the `observed` count completed
the currently implemented HTTP-code observation, and expectations beyond that
assertion remain unverified. On the pinned local corpus, this slice replayed
780 cases: 664 observed, 116 failures, 0 unhandled. Failure categories are
retained per-case in the output; do not infer engine incompatibility without
examining the record and reason.

## 中文说明

可通过 `python3 verification/reference-regression/run_batch.py
/opt/modsecurity-3.0.17/test/test-cases/regression` 按来源索引批量回放。每条
JSONL 记录保留解析后的原始用例及成功的原生观测，末尾给出总数。适配器不支持的形状标记
`unhandled`；规则拒绝、运行器错误和预期不符标记 `failure`。相对规则包含路径以源夹具目录
为工作目录解析。本次固定本地语料回放 780 条：664 条完成观测、116 条失败、0 条未处理。
这是回放分母而非通过率；当前仅验证 HTTP 状态码观测，其他预期仍未验证。逐例原因保留在
输出中，不能不检查原因便认定为引擎不兼容。

适配器将请求及响应头、夹具中的响应状态码（缺省时才使用 200）及字符串数组正文分块传入原生公开 API。在请求头、（如有）请求正文、响应头和响应正文阶段后，记录每阶段返回码及结构化干预字段（是否存在/是否中断、状态码和 URL）。夹具的 `http_code` 与最后一次观测到的干预比较；没有干预时按 200 处理。阶段观测用于诊断。遇到不支持的数据形状或格式错误的运行器输出时明确失败。第一个回归记录是解析错误，因此使用 `action-block.json` 的第二条记录。

预期输出为 `HTTP 400 matches fixture expectation`，并附真实阶段轨迹。可运行 `python3 -m unittest verification/reference-regression/test_runner.py` 执行已知答案、区分性状态码不匹配及格式错误输入测试。这只是本地夹具执行工具，并未覆盖完整回归集；尚未规范化或断言所有可观察结果，也未断言完整日志、捕获值或集合。不会访问任何在线目标。

The adapter's source-indexed batch records classify failed replays as
`reference_load_rejection`, `http_assertion_mismatch`, or an adapter transaction,
runner, or unclassified error. A failed HTTP assertion retains actual stage
observations in its reason; a reference load rejection has no transaction
observations and is not treated as an engine mismatch. Re-run the same command
to retain a JSONL index of each source file and record ordinal. On the pinned
local corpus in this run: 780 cases, 664 observed, 116 failures (105 reference
load rejections, 11 HTTP assertion mismatches), and 0 unhandled. These are
replay categories, not pass claims; observations beyond HTTP status remain
missing. A disruptive-rule control confirms that the server-log callback
produces no message for the deny rule, while the public transaction channel
reports its HTTP 418 intervention. The runner defaults to the upstream plain-
text server-log callback and retains its text separately from RuleMessage
records. Set `MODSEC_REFERENCE_LOG_MODE=rule_message` to exercise that separate
mode. `expected.error_log` is checked as a regex search over captured callback
text; debug and audit log assertions remain unavailable. Synthetic tests cover
matching, nonmatching, and empty regex expectations.
