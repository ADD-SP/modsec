# #997 explicit case-option override supplement / 显式大小写选项补证

## English

Participating implementation-team measurement, **not independent review or verification**. Requested missing scope: public review #6382922779 on #997. Measured Rust source: `b0e7270f56bfadb1fc47dbcbf3b95e900dde3892`; no production or primary-repository edits. This supplements the earlier before/after evidence; it does not claim a new original-baseline measurement. Historical unspecified rule bytes are not claimed replayed; fixtures here are constructed benign fruit labels.

**Result:** both clients loaded the identical physical rules; all **36/36 ordered retained-message snapshots agree**, and each side's complete repeat agrees. `(?-i)` disables default caseless selection for both ordinary `RESPONSE_HEADERS` values and `&RESPONSE_HEADERS` counts. For `/ (?-i)^X-Basket$ /` (spaces here explanatory only; exact bytes below), `X-Basket=apple` yields apple/count 1 and `x-basket=apple` yields no selected value/count 0. The lowercase override reverses those results. Mixed `X-Basket=apple;x-basket=pear` yields apple/count 1 for uppercase override and pear/count 1 for lowercase override. Two same-case fields yield apple and pear predicate matches/count 2 only for the matching override. See `override-matrix.tsv` and full raw observations.

Exact representative rule bytes (full file is authoritative):
```apache
SecRule RESPONSE_HEADERS:/(?-i)^X-Basket$/ "@streq apple" "id:975026,phase:1,pass,log,msg:'override-upper:RESPONSE_HEADERS:@streq apple:phase1',logdata:'fruit-label'"
SecRule &RESPONSE_HEADERS:/(?-i)^X-Basket$/ "@eq 1" "id:975029,phase:1,pass,log,msg:'override-upper:&RESPONSE_HEADERS:@eq 1:phase1',logdata:'fruit-label'"
```

Controls: literal upper/lower, implicit regex upper/lower and explicit `(?i)` all select both cases in the measured inputs. Anchored near-name `X-Baskets` and absent `X-Other` select no values/count 0. Empty `X-Basket` selects no apple/pear predicate but counts 1 for uppercase override. Phase 1 and 3 are both observed: early fields are present at both phases; delayed fields are absent at phase 1 (count 0) and present at phase 3. Final fresh uppercase transactions check against previous state leakage. 18 transactions, 2 snapshots each; this is not random testing or a comprehensive proof. Distinct `&RESPONSE_HEADERS_NAMES` is intentionally not remeasured or conflated with ordinary value/count paths.

### Method and reproduction

- Installed unmodified reference: pkg-config `modsecurity` 3.0.17, runtime `ModSecurity v3.0.17 (Linux)`. No upstream build/edit, instrumentation, intervention calls, network traffic or security corpus. Only public API synthetic offline transactions, pass/log rules.
- C++17 source compiled directly with `c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity)`; Rust temporary example compiled via `cargo run --locked -p modsec --example override997 -- <fixture-root>` in a disposable source export. Actual commands are in `run.sh`, versions/settings in `versions.txt`; Cargo.lock SHA-256: `3521f3af5b8ee1bcf8b876ca85f2c63171c11e569a3f95b89534dbced5e43124`.
- Both clients read the same `rules.conf` and `inputs.tsv`, in physical file order. Rules load once per client process; fresh transaction per row; connection, URI/method, optional early response attach, request headers/snapshot, request body, optional delayed attach, response headers/snapshot. Verified C++ call: `processURI("/fruit","GET","1.1")` (**URI first, method second**); Rust: `Request::with_uri(b"GET",b"/fruit")` (method first).
- Observations come from ordered public host-retained `tx.m_rulesMessages` (`modsecurity/rule_message.h`, C++) and `tx.messages()` (Rust), preserving ID, msg and data. Phase integer returns are not matching observations. Fixed literal logdata is intentional; projected metadata/logdata behavior is not tested.
- No normalization of stdout is necessary or applied. Compare load result, transaction/snapshot keys and every ordered ID/msg/data tuple. Response snapshots retain earlier phase-1 messages. Native stderr includes original nondeterministic timestamp/unique-ID/path/engine wording; preserved raw, not equated to Rust compiler stderr. Comparison omits those non-comparable diagnostic streams rather than erasing evidence. No environment dump collected.

From repository containing measured commit (extract this evidence directory anywhere, then):
```sh
mkdir -p /tmp/override997/checkout
git archive b0e7270f56bfadb1fc47dbcbf3b95e900dde3892 | tar -x -C /tmp/override997/checkout
bash /path/to/evidence/run.sh /tmp/override997/checkout
```
`generate.py` deterministically creates all fixtures; `compare.py` checks both loads, exact 36-snapshot structure, ordered observations, and both repeats; `comparison.json` records results. Build C++: passed; locked Rust example build/execution: passed; repeat executions/comparison: passed. Tests, Clippy and formatting are separate and **not run** for this source-only measurement deliverable; no changed production code. Archive contains sources, rules, input, reproduction commands and raw text only, no binary or build cache.

## 中文

这是参与实现团队的定向补测，**不是独立审查或独立复验**。针对 #997 审查 #6382922779 缺少的 `(?-i)` 对照，实测 Rust 完整提交为 `b0e7270f56bfadb1fc47dbcbf3b95e900dde3892`。未修改生产源码或主工作区；不声称重跑未知历史规则，也不声称这是新的原始修复前测量。

两端从同一物理文件加载同一规则、按同一顺序输入，**36/36 个有序保留消息快照一致，双方重复运行亦一致**。`(?-i)` 对普通 `RESPONSE_HEADERS` 值选择和 `&RESPONSE_HEADERS` 计数均恢复大小写敏感：大写锚定选择器只选 `X-Basket`，小写选择器只选 `x-basket`；混合名称分别选出 apple/1 与 pear/1；同名重复字段计数为 2。字面名称、隐式正则和 `(?i)` 对照均忽略名称大小写。近名、缺失、空值、重复名称、新事务，以及提前/延迟添加响应头和阶段 1/3 均有记录。不同的 `&RESPONSE_HEADERS_NAMES` 不在本次补测范围内。

参考端使用未修改的已安装 3.0.17，现场以 C++17 和 `pkg-config --cflags --libs modsecurity` 编译公开客户端；Rust 在一次性导出中以锁定依赖编译临时 example。C++ URI 参数顺序已核对为 URI 后 method；无干预调用、插桩或外部流量。直接记录公开宿主保留的有序 ID/msg/data，而非将阶段整数返回值当作匹配证据。stdout 无规范化；原始 stderr 保留其随机 ID/时间等，不与 Rust 编译诊断强行逐字比较。上方命令、版本、规则、输入、矩阵、原始输出和比较脚本可复现结论。构建与执行、重复对照通过；测试、Clippy、格式检查未运行。结论仅限这些离线合成水果标签，不构成完整兼容性证明；存档不含二进制。
