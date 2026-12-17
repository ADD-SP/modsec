# Ordinary terminal RESOURCE label comparison

Run `bash verification/T2585/reproduce.sh NEW_OUTPUT_DIRECTORY` from the exact product checkout. The script temporarily installs the checked-in Rust client as a Cargo example, source-builds both public clients, removes the temporary example, then runs the same checked-in synthetic rules in isolated processes. Native uses image-provided unmodified v3.0.17; Rust uses locked inherited Cargo settings. No external requests, instrumentation, persistent backend or detector tests are used. The nonterminal `space-value` files are exploratory native-only observations, excluded from the repaired comparison.

The scoped manifest contains 42 configurations (24 accepted); the script requires a fresh output directory and asserts fixed counts, phase/RESOURCE records and known garden messages where present. Plain trailing comments/words remain selected label bytes, not zero-length labels. Quoted, escaped or macro-bearing trailing suffixes and include-source boundaries remain outside this partial repair.

Normalization compares admission, selected RESOURCE bytes (hex), ordered rule IDs, message bytes and logdata bytes. Phase 1/2 returns are asserted separately. Native count/error wording and nondeterministic warning metadata are not compared. Raw stdout/stderr are retained. This finite author check does not establish audit-sink parity, includes, response-phase behavior, independent verification or general compatibility. See `verification/gaps/T-2585-literal-empty-setrsc.md`.

# 普通终端 RESOURCE 标签对照

在固定产品检出目录运行 `bash verification/T2585/reproduce.sh NEW_OUTPUT_DIRECTORY`。脚本临时将已提交的 Rust 客户端作为 Cargo example，编译两个公开客户端，删除临时 example，然后在隔离进程中运行相同的合成规则。原版使用镜像提供的未修改 v3.0.17；Rust 使用锁定依赖及继承的 Cargo 设置。不使用外部请求、插桩、持久后端或检测器测试。非终端 `space-value` 文件是仅在原版执行的探索观察，不纳入本次修复对照。

固定范围清单包含 42 个配置（24 个被接受）；脚本要求全新输出目录，断言固定数量、阶段/RESOURCE 记录以及适用配置中的 garden 消息。末尾普通注释/词语属于所选标签字节，并非零长度标签。带引号、转义或宏的末尾后缀及 Include 源边界不属于本次部分修复范围。

规范化比较加载接受与否、所选 RESOURCE 字节（十六进制）、有序规则 ID、消息及 logdata 字节，并分别断言阶段 1/2 的返回值。不比较原版规则计数、错误措辞或非确定性警告元数据，保留原始 stdout/stderr。本次有限作者自测不证明审计输出一致性、Include、响应阶段、独立复验或全面兼容。详见 `verification/gaps/T-2585-literal-empty-setrsc.md`。
