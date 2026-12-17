# T2012 participating paired before/after measurement / 参与式修改前后对照

Before Rust: `9cc7b61a45767303604f19cd6a1a876b8e690129`.
After Rust / PR #997: `0b3daaa4e7d9b334394e2a3375b109b4a44a2de7`.
Reference: installed, unmodified ModSecurity 3.0.17, public C++ API; freshly compiled C++17 clients, no upstream build or edits. This is implementation-team Designer evidence, **not an independent review or verification**.

修改前后提交如上。基准是已安装未修改的 3.0.17，经新编译的 C++17 公开客户端调用；未构建或修改上游。本证据来自实现团队参与式 Designer，**不算独立审查或复验**。

## Actual outcome / 实测结果

Reused the original before archive `97b6b3b2-839a-4b94-8729-4d76c98d3758` unchanged in `before/`; did not rerun before pairs. Ran the same physical `rules.conf` and `inputs.tsv` on both newly source-built after clients, then repeated. All 18 transactions / 36 cumulative snapshots loaded and completed. Before: 12/36 equal, 24/36 different. After: **36/36 ordered retained (id,msg,data) lists equal, no residual in measured scope**. Reference before/after raw output is byte-identical. Each after consumer is byte-identical on repetition. A second clean exported checkout independently rebuilds both clients and repeats the same inputs; outputs and results are retained in `clean2/`.

原修改前归档完整保存在 before/，未重复执行修改前对照。修改后两端新编译客户端读取完全相同物理规则和输入文件，再重复运行。18 个事务、36 个累积快照全部完成：修改前 12 对相同、24 对不同；修改后 **36 对有序保留 (id,msg,data) 完全一致，所测范围无残留**。原版前后输出字节一致；两端修改后重复输出各自字节一致。另一个干净导出检出重新编译并执行，两端结果存入 clean2/。

### Original discriminating statement bytes / 原始判别规则字节

```apache
SecRule RESPONSE_HEADERS:/^x-basket$/ "@streq apple" "id:710085,phase:3,pass,log,msg:'fruit-710085',logdata:'label-710085'"
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@streq apple" "id:710073,phase:3,pass,log,msg:'fruit-710073',logdata:'label-710073'"
SecRule &RESPONSE_HEADERS:/^x-basket$/ "@eq 1" "id:710090,phase:3,pass,log,msg:'fruit-710090',logdata:'label-710090'"
```

`upper-delayed` input line is `upper-delayed\tdelayed\tX-Basket=apple` (\t means tab); both clients invoke GET /fruit, process request headers/body, attach that response header, process response headers. Before reference retained 710085 and 710090 while Rust did not; after both retain them, including exact `fruit-ID` message and `label-ID` data. Reverse-case `lower-delayed` retains original-name 710073 on both after, reference only before. Full statement bytes and input bytes are authoritative in each rules.conf/inputs.tsv; rule-index.tsv maps every check to selector/operator/phase. Original #976 historical ordinary-value fixture was unavailable at design time; **no claim of replaying an unavailable historical fixture**. This replays our preserved original counterexample and controls, not a substituted fixture. #997 public discussion had zero entries when read for this run.

upper-delayed 的实际文件行为：GET /fruit，请求头及请求体后附加 X-Basket: apple，再处理响应头。修改前仅原版保留 710085、710090，修改后两端均保留其完整消息及数据。反向大小写 lower-delayed 对 710073 亦由差异变为一致。精确规则及输入以归档文件为准。#976 历史普通值完整夹具在设计时不可用，**不声称执行了缺失的历史夹具**；这里重放的是本团队保存的原始反例及控制，未替换输入。

## Controls and boundaries / 控制与边界

Original-name and lower-case anchored selectors, explicit (?i), literal upper/lower keys; ordinary fruit @streq apple/pear/plum, empty @rx ^$, selected value counts 0/1/2/3, separate #976 &RESPONSE_HEADERS_NAMES counts, repeated same and mixed case, absent X-Other, anchored near-name X-Baskets, empty value, fresh transactions, phase 1 early attachment versus phase 3 delayed attachment. 146 pass/log rules per shared set. C++ processURI("/fruit","GET","1.1") is URI-first then method; first two retained IDs 709998/709999 and msg/data verify GET and /fruit in every snapshot. Phase integer returns are not match observations. Retained ordered triples are compared without normalization; compiler timing/path stderr is preserved separately. No intervention calls, instrumentation, traffic, policy/security tests or official corpus. No complete audit-log equivalence claim. Explicit (?-i) override and unmeasured selectors are outside this fixed original fixture, not established by this report.

覆盖原名/小写/显式 (?i)/字面键、普通水果值、空值、值计数及单独名称计数、重复/混合大小写、缺失/近似名、新事务、提前与延迟响应可见性。C++ URI 在前，方法在后，控制消息验证调用顺序；比较实际宿主有序消息，非阶段返回值，无消息规范化。无干预、插桩、流量或安全测试。未声明完整审计日志等价；显式 (?-i) 及未测选择器不在本固定夹具范围。

## Reproduce / 复现

### Explicit case override supplement / 显式大小写覆盖补证

To address review #6382922779, a separate constructed fruit-label measurement is retained under `evidence/override/`. It is supplemental participating-team evidence, not independent review, and does not claim replay of unavailable historical bytes or a new before-fix baseline. A freshly compiled C++17 client against installed unmodified v3.0.17 and a Rust client at `b0e7270f56bfadb1fc47dbcbf3b95e900dde3892` read identical physical rules and inputs. All 36 ordered retained-message snapshots agree, and each client repeats byte-for-byte. `(?-i)` selects only the exact-case name for both ordinary values and `&RESPONSE_HEADERS` counts; literal, implicit regex and `(?i)` controls remain case-insensitive. Near-miss, absent, empty, repeated, fresh-transaction and early/delayed phase visibility cases are included. Full commands, version details, shared fixtures, raw outputs and comparison are in `evidence/override/REPORT.md`; this finite observation is not a general compatibility proof.

为回应审查意见 #6382922779，`evidence/override/` 保存了独立构造的水果标签补测。它属于实现团队参与式证据，不是独立审查；不声称重放不可得的历史字节，也不是新的修复前基线。针对 Rust 提交 `b0e7270f56bfadb1fc47dbcbf3b95e900dde3892`，以新编译 C++17 客户端调用已安装未修改的 v3.0.17；两端读取相同物理规则和输入，36 个有序保留消息快照全部一致，双方重复结果逐字节稳定。`(?-i)` 对普通值选择及 `&RESPONSE_HEADERS` 计数均仅选择名称大小写精确匹配；字面、隐式正则和 `(?i)` 控制仍大小写不敏感。包括近名、缺失、空值、重复、新事务及提前/延迟阶段可见性。完整命令、版本、共享夹具、原始输出和比较见 `evidence/override/REPORT.md`。该有限观测不构成普遍兼容性证明。

For standalone reproduction from the exact measured source SHA, use `evidence/override/run.sh` as documented in its report; it compiles the reference client and the temporary Rust example from source. / 从精确测量提交独立复现，按补证报告运行 `evidence/override/run.sh`；该脚本从源码编译参考端及临时 Rust 示例。

Export the exact after SHA into a disposable directory, copy `after/` there as `evidence/`, run `bash evidence/run.sh`, `bash evidence/repeat.sh`. run.sh compiles public C++ via `c++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` and copies client.rs temporarily into crates/modsec/examples/hpc_after.rs, then `cargo run --locked -p modsec --example hpc_after -- "$PWD/evidence"`. Both clients use identical physical files and row order. Run `python3 evidence/compare.py` for ordered raw-message comparisons. `verify.py` checks all saved before/after/clean2 relations. No binaries included; no repository source edits. Versions, commands, locked dependency revision and reference tarball hash are retained. Relevant environment overrides: none supplied. Build/run passed; general regression tests, Clippy, formatting were not executed here (consumer measurement only), and no upstream-build evidence from others is adopted.

在准确修改后提交的临时导出检出中，将 after/ 复制为 evidence/ 并运行上述脚本，即可由源码重建两端。两端同文件同顺序。verify.py 验证所保存全部前后及第二检出结果。归档无二进制；未改仓库源码。版本、命令、锁定版本、原版源码包摘要均保留；未提供环境覆盖。此任务仅客户端测量，构建和执行成功；未执行通用回归、Clippy 或格式检查，也不采用他人的上游构建证据。
