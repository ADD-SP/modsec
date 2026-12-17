# T1983 native retained-message measurement (participating designer evidence)

## Scope / 范围

A fixed one-off C++17 consumer of unchanged installed native ModSecurity v3.0.17 public APIs. Synthetic benign fruit rules only; no security testing, network traffic, hooks, callbacks, instrumentation, intervention queries, bodies, real policies or general runner. No repository edits. This is native measurement, NOT independent Rust verification, acceptance, corpus coverage or engine compatibility proof. Native library was already installed; we compiled only this client from the supplied source. The reference archive digest and installed runtime identity are recorded, not a fresh rebuild or full source-tree authenticity audit.

固定的一次性 C++17 客户端，仅使用已安装、未修改的 v3.0.17 公开接口和无害 fruit 标签。无网络、钩子、回调、插桩、干预查询、请求体、真实策略或通用执行器；未修改仓库。这是参与设计者提供的原生测量，不是 Rust 独立复验、验收或完整兼容性证明。只编译客户端，不重新构建原生库；记录归档摘要及运行库标识，不声称重新审计整个源码树。

## Exact inputs / 精确输入

`fruit.conf` is the entire LF-terminated physical config, SHA-256 `d39bc2389435ee5067e863266cdd395b2662c5cad4759dd27ac7619fa84373c8`. The native client reads that file once in binary mode then calls public RulesSet::load. SecAuditEngine Off prevents audit-file sinks. Explicit pass,log is present on both phase-one rules. Repeated tags are fruit,fruit. Rule 73022 has NO msg or logdata action. Config is reused across exactly two fresh transactions: GET /fruit then GET /vegetable. No headers, body, connection call or response stages; processURI(uri,"GET","1.1"), processRequestHeaders(), then processLogging(). Host protocol HTTP/1.1 maps to native version argument 1.1. `rust-input.txt` contains these exact physical rule bytes hex-framed for the author's existing --stage --retain-v1 producer; it was prepared here, NOT executed here. Author must confirm actual Rust consumption and retain its own source/association receipts.

`fruit.conf` 为完整 LF 结尾配置；两个新事务依次 GET /fruit、GET /vegetable，无头部、请求体、连接或响应阶段。两条规则均为第一阶段 pass,log；73022 未声明 msg/logdata。`rust-input.txt` 用同一物理规则字节生成，仅供作者执行；本证据不声称已执行 Rust，作者须确认真实读取及关联回执。

## Reproduce / 复现

Restore each text member of the JSON artifact's `files` mapping under a new scratch directory, not a repository. From that directory:

```sh
g++ -std=c++17 -Wall -Wextra -pedantic client.cpp $(pkg-config --cflags --libs modsecurity) -o native >build.stdout 2>build.stderr
./native >native.stdout 2>native.stderr
sha256sum fruit.conf client.cpp rust-input.txt
```

Both final build and run exited 0; build stdout/stderr empty. No borrowed executable/script artifacts used. C++ consumer source is self-authored MIT-licensed; linked upstream ModSecurity is Apache-2.0. `environment.txt` records only allowlisted version/build/path data. Optional native libraries are installed upstream build components, not newly introduced project dependencies. No Rust build/test/Clippy/fmt run by this participant (Rust assignment held by author).

将 JSON 的 `files` 各文本成员还原到新的临时目录，运行上述命令。最终编译和运行均退出 0，编译输出为空；未借用其他工件的可执行文件或脚本。环境文件仅包含复现所需版本、构建选项和路径。该参与者未运行 Rust 检查。

## Raw record schema / 原始记录

Tab-separated. Hex fields are lowercase exact bytes; an empty hex field is available zero-length data, NOT unavailable and NOT proof an action was absent. VERSION is runtime whoAmI. LOAD is actual public load return then parser-error hex; nonnegative successful load count is 2. TX: zero-based input ordinal, tx.m_id hex, URI hex, method hex, native version arg hex. ENGINE_STATE: ordinal, getRuleEngineState integer. RETURN: ordinal, public call name, actual integer return. SNAPSHOT: ordinal, observed boundary, tx.m_id hex, complete m_rulesMessages count. MESSAGE: ordinal, boundary, zero-based retained-list position, rm.m_transaction.m_id hex, rm.m_rule.m_ruleId, rm.getPhase(), m_message hex, m_data hex, m_tags count, each ordered tag hex. Both snapshots are of the SAME retained list; HEADERS plus LOGGING records must NOT be counted as separate emitted occurrences. For the stage consumer use LOGGING once per transaction.

The source-built producer now additionally emits `LOAD_INPUT` with the exact bytes read from `fruit.conf` immediately before loading. After the successful `RulesSet::load` return it creates `LOAD_INSTANCE` ordinal 0; each TX record carries that ordinal together with the actual transaction ID. The ordinal denotes this producer's one load call, not a native library-issued identifier. Thus the record establishes a measured source-bytes → load-call → transaction association without claiming a native profile ID or stable identity across runs. The TX columns are ordinal, load-instance ordinal, actual tx.m_id hex, URI hex, method hex and protocol argument hex.

The conversion KAT rejects an out-of-range/missing load ordinal, absent load-instance receipt, empty or duplicated transaction ID, and incomplete transaction records. Producer-local transaction IDs are association evidence only; native and Rust IDs are not cross-producer join keys. Input bytes and native load-call association are observed for this native producer. Inventory declaration/profile equivalence across producers, callback registration, action-presence semantics, and any general compatibility claim are not established by this fixture. The paired-report gate remains unavailable unless each side supplies matching explicit inventory-bound load observations; a matching label alone is insufficient.

记录以制表符分隔，hex 为精确原始字节；空字段是可读取的空字节，而非不可用或缺少 action 的证明。MESSAGE 中保留事件顺序、规则 ID、公开阶段、消息及数据和重复标签。HEADERS 与 LOGGING 是同一保留列表的两次快照，不能重复计数；阶段消费者只取 LOGGING。

## Measured outcomes / 实测结果

Load return 2, empty parser diagnostic, runtime ModSecurity v3.0.17 (Linux). Both fresh transactions engine-state 1; URI, HEADERS, LOGGING return 1 for each. Matching transaction contains exactly two messages at both snapshots:

- position 0: rule 73021, getPhase 1, message `apple-label` (6170706c652d6c6162656c), data empty bytes, tags [`fruit`,`fruit`] (6672756974 twice).
- position 1: rule 73022, getPhase 1, message empty bytes, data empty bytes, zero tags.

Fresh /vegetable transaction contains zero retained messages at HEADERS and LOGGING, proving no retained-message leakage in these two transactions. Each message's transaction ID exactly matches its own enclosing public tx.m_id; two distinct IDs observed. IDs are nondeterministic and raw IDs are retained; normalization, if needed downstream, maps distinct per-input IDs without merging them. No other fields normalized here. native.stderr preserves default local diagnostic output but is NOT parsed for any actual observation, identity or authenticity claim.

匹配事务按顺序保留 73021、73022；前者消息 apple-label 和重复 fruit 标签，后者消息/数据为空且无标签。新鲜不匹配事务两次快照均为空；消息关联的公开事务 ID 与该事务一致，两个事务 ID 不同。原始随机 ID 保留，未进行规范化；stderr 仅原样保留，不作为实测字段来源。

## Limitations / 限制

Public m_message/m_data are strings and do not reveal absent-vs-explicit-empty action presence. Absence of msg/logdata on 73022 is a fact about the exact input only. Do not fabricate unavailable field receipts or claim native optional None from these empty strings. No callback registered, no intervention/status observations, no request-body/response phase observations, no engine/native equality judgment. log callback registered receipts must remain unavailable. Paired reports require the author's authentic input, load-instance, stage/transaction and protocol association receipts; this artifact alone cannot supply Rust or inventory authenticity. Only two fixed inputs, two rules, one library environment measured. The initial client presentation mistakenly added 1 to rm.getPhase(); this was corrected before final build/run. `initial-format.*` is historical non-authoritative output with wrong displayed phase 2, preserved solely for traceability. Final `native.stdout` uses actual unmodified accessor (1).

公开字符串无法区分 action 缺失与显式空值。不可伪造 None、回调注册、干预、状态、未执行阶段或双方相等回执。两侧报告仍需作者提供真实输入、加载实例及阶段/事务关联。只测两个固定输入和一个环境。初稿曾错误对阶段加一，已修正并重新编译运行；initial-format 文件仅保留历史错误输出，最终 native.stdout 阶段为公开返回值 1。
