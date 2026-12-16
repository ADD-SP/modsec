# T-1540 native keyed GLOBAL count measurement / 原版 GLOBAL 键计数实测

## English

Participating designer (author-side measurement, NOT independent verification).
Local offline synthetic fruit labels only; no network requests, interventions,
timers, source patches, instrumentation, production linkage or repository edits.
Reference: public installed ModSecurity v3.0.17 (Linux), Apache-2.0.
The prescribed source archive SHA-256 is recorded in environment.txt.
Relevant source files match the archive byte-for-byte (source-check.txt).
Installed build has LMDB disabled; ordinary in-memory collection backend is used.

Reproduce in the prescribed image, extracting this folder under any scratch path:

    cd /tmp/t1540-native
    ./reproduce.sh

This expands to:

    g++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o client >build.log 2>&1
    ./client rules.conf uris.txt >native.txt 2>native-server-log.txt
    ./client negative.conf uris.txt >negative.txt 2>negative-server-log.txt

Physical shared input: rules.conf (not generated variants), uris.txt (14 fresh
transactions in exactly that order), GET, version 1.1; one Engine and one reused
RulesSet. Native processURI argument order is URI, METHOD, VERSION. No
processConnection, request body or logging phase is called. Rules messages are
read through public tx.m_rulesMessages, m_rule.m_ruleId, m_message and m_data.
Rules use only pass/log or pass/nolog. Server-log fallback output is preserved
separately, not suppressed or interpreted as retained messages.

Observed native LOAD 21, no parser error. Each transaction processURI and
processRequestHeaders returned 1. Complete ordered retained message IDs, texts
and data are in native.txt; summary.txt retains ordered IDs and message counts.

Count results (post-mutation label, companion, another):
fresh 0,0,0; set 1,1,0; fresh 1,1,0; empty 1,1,0; fresh 1,1,0;
delete 0,1,0; repeated delete 0,1,0; fresh 0,1,0;
another 0,1,1; fresh 0,1,1; other bucket 0,0,0;
return to first bucket 0,1,1; reset 1,1,1; fresh 1,1,1.
Before-consumer IDs 154010/154011 establish action causality in each transaction.
IDs 154030/31,154040/41,154050/51 establish eq0/eq1 for each literal label.
Empty is a present value, created through already supported missing RHS macro;
scalar empty regex 154061 matches only after empty assignment and fresh read,
not missing/deleted/other bucket. Apple/grape scalar matches (154060/154062)
carry actual GLOBAL macro readback in m_data. Companion pear remains visible;
another plum does not revive label. Constant GET rule 154070 matches every tx.
Other bucket is selected by literal initcol, with no computed binding.

Paired error input negative.conf differs by malformed initcol:global missing
equals, retains an ordinary count consumer. Native LOAD -1, parser/action
rejection, no transactions (negative.txt). Rust author should assert the actual
structured load-error variant on this same physical input, not error wording.

Source design basis:
src/variables/variable.h VariableModificatorCount::evaluate evaluates the base
selector, counts returned values and emits one decimal count candidate. Thus
missing gives "0" and a stored empty value gives "1".
src/variables/global.h Global_DictElement::evaluate resolves the literal member
using active GLOBAL collection key and WebAppId.
src/actions/init_col.cc InitCol::evaluate binds literal GLOBAL key immediately.
src/collection/backend/in_memory-per_process.cc provides ordinary member lookup.
For Rust, compile.rs currently handles TX/request counts but not literal GLOBAL
counts; the new selector should use the existing GLOBAL lookup and existing
visibility/key context, not enumerate collections or alter expiry. Missing vs
Some(empty) is the distinguishing condition, not byte length. Reuse typed errors.

Environment/dependency note: environment.txt records compiler, pkg-config,
linked libraries, optional component configuration and relevant environment.
Read-only inspection of bundled LICENSE, SECURITY.md and CHANGES confirmed
Apache-2.0/source origin and enumerated upstream advisory fixes through 3.0.17.
This is a local published-history check, NOT an online current advisory
attestation or security test. No dependencies were added; cargo audit/deny,
Rust release-age checks, Rust build/tests/Clippy/fmt are not performed here.
Rust measurement and permanent bilingual repository evidence belong to author.

Limits: only exact fixture and ordinary in-memory, one Engine/reused RulesSet,
fresh transactions, literal keyed count @eq0/@eq1, literal two-bucket isolation.
No concurrency, expiry, persistence, enumeration, computed binding, other
namespaces, body/response/audit logging or arbitrary numeric operators claimed.
Build and native execution succeeded; this artifact does not assert Rust parity
or independent verification.

## 中文

本报告是参与设计者的作者侧原版实测，不是独立复验。仅本地离线合成果实标签；
未发起网络请求、未修改原版、未插桩、未使用阻断或定时器、未编辑仓库。
原版为公开安装的 v3.0.17（Linux），Apache-2.0；源归档校验及相关源文件逐字节
比对见 environment.txt、source-check.txt。LMDB 未启用，使用普通内存集合。

在规定镜像内解压到临时目录后执行 ./reproduce.sh；上文列出全部实际命令。
两端应共用 rules.conf 和 uris.txt 的物理文件，不替换规则。每次新建事务，
复用同一个 Engine/RulesSet，顺序为文件列出的 14 次 GET，协议版本 1.1。
通过公开规则消息列表读取规则 ID、消息及数据；默认服务器日志另存，
不与保留消息混淆。不调用连接、请求体、响应或日志阶段。

原版加载 21 条，错误为空；每次 URI 和请求头处理均返回 1。详细保留消息
顺序、正文和数据见 native.txt，规则 ID 和消息数摘要见 summary.txt。
修改后 label/companion/another 的计数依次是：
0,0,0 → 1,1,0 → 1,1,0 → 1,1,0 → 1,1,0 →
0,1,0 → 0,1,0 → 0,1,0 → 0,1,1 → 0,1,1 →
其他桶 0,0,0 → 返回原桶 0,1,1 → 1,1,1 → 1,1,1。
因此空值仍存在（计数 1），删除后为 0；独立标签保持不变，其他桶隔离。
前后消费者证明同一事务内的动作因果顺序；后续新事务证明共享状态。
空值由缺失 RHS 宏建立，空标量正则仅匹配已存储空值，不匹配缺失值。
苹果、葡萄的标量消费者数据保留实际宏读取；常量 GET 规则每次均匹配。
没有计算绑定。

negative.conf 使用缺少等号的 initcol:global，同时保留普通计数消费者。
原版加载 -1，属于解析/动作加载拒绝，未运行事务；Rust 应在同一文件上
断言实际的强类型加载错误，而不是比对错误文案。

源码依据：VariableModificatorCount 对底层选择器的结果个数计数并产生一个
十进制候选；Global_DictElement 按当前绑定键及 WebAppId 查找指定标签，
InitCol 立即绑定键。Rust 应复用既有 GLOBAL 查找与可见性语义，区分
None 和 Some(空值)，不能用字节长度判断存在性，也不需要枚举或更改过期策略。

只检查了本地公开发布的 LICENSE、SECURITY.md、CHANGES；不是在线最新公告
证明或安全测试。未增加依赖，未运行 Rust 构建/测试/Clippy/格式检查；
Rust 实测和永久双语仓库记录由作者完成。本证据仅覆盖上述精确内存用例，
不宣称覆盖并发、过期、持久化、枚举、计算绑定、其他命名空间、
请求体/响应/审计日志或任意数值运算，也不宣称 Rust 已兼容。
