# T-1247 native GLOBAL label measurement / 原生 GLOBAL 标签测量

Participating-designer native-only evidence; not independent replay or a paired
compatibility result. Original candidate: public #665 comment 7750990750 reports
native apple/apple versus Rust absent/apple after 2.5 seconds on Rust SHA
`ae9e28ac6c2909358b5487ca6762d363816db3eb`. Those are reported original outcomes,
not Rust results measured here. Original comment artifact could not be read
(`artifact unavailable`), so this preserves newly specified fixture bytes,
not a claim that the original physical fixture was recovered.
Status remains open for author pairing and independent integrated replay.

## Reproduction
Restore the artifact directory into writable scratch in the supplied reference
image. `cd /tmp/T1247-native && ./reproduce.sh` rebuilds client and executes all
fixtures. The exact input path is `$PWD/<layout>.conf`, passed as argv[1]; argv[2]
is requested natural wall-clock starting fraction 0.10 or 0.80. `summary.txt`
indexes the raw files; raw files also retain default native server log output.
Executable `client` and complete `client.cc` are retained. No socket calls: the
synthetic processConnection supplies metadata only. processURI(uri,"GET","1.1")
uses the documented argument order. Public m_rulesMessages fields are retained.
Every new read is a fresh Transaction sharing one ModSecurity and RulesSet.
Each process has fresh local in-memory state; no SecDataDir/external storage.

The base combined fixture has three rules: seed assignments/expiry in one list,
then independent positive and baseline pass/log markers. Read markers also run
on seed for an immediate control. Separate splits the seed actions into three
rules (five total). Neither base fixture explicitly initializes a binding;
GLOBAL's existing default binding is used. The `bound-*` controls prepend a
common `initcol:global=apple` SecAction to every transaction before all rules:
four/six rules including binding, with the same three/five physical probe rules.
`lower` changes ONLY the expiry namespace from GLOBAL to global; assignment and
query namespaces remain GLOBAL. `upper` preserves uppercase expiry. All labels
are synthetic benign fruit values. No chains, resource/IP or other collections.

Natural start fractions are obtained by ordinary sleep, not time adjustment.
Reads at nominal elapsed 0,1.8,2.1,2.5,3.1,4.3 seconds include actual monotonic
elapsed and wall_before/wall_after epoch seconds with fractions. Seed brackets
are recorded separately. No instrumentation, clock mutation, network traffic,
security testing, credentials, sessions, real hosts or production linkage.

## Results
All sixteen runs loaded successfully (3/5 base rules, 4/6 bound rules).
All connection, URI and headers return values were 1. All seed and immediate
fresh reads emitted both apple markers. Uppercase expiry retained both markers
through elapsed 4.300050–4.300501 seconds, independent of layout, start fraction
and binding. Lowercase expiry retained positive at 1.8 seconds and did not emit
positive at 2.1, 2.5, 3.1 or 4.3 seconds; baseline emitted throughout. Both
fractions and both layouts gave this same pattern, with/without explicit binding.
These observations do not show coarse-second rounding or action-list scheduling
as the cause of the uppercase-case persistence. They distinguish casing in the
measured fixtures; exact equality and all possible timer implementations remain
unmeasured. No fixed timer semantic is inferred from only these sample points.

See summary.txt and raw files for actual times and every message. Both markers
immediately positive is required as the control. An absent positive marker means
the independent ordinary @streq apple rule did not match; this does not separately
prove physical collection deletion. Baseline remains the separate control.
No normalization of raw outputs, and no internal collection reads.

The spelling contrast is intentional. Noninvasive reading of unmodified
src/actions/expire_var.cc shows the expiry collection string is compared against
literal lowercase `global`. This source observation is NOT a substitute for the
measured outcomes, nor an assertion of a Rust root cause. Earlier T1209 separate
action fixtures used lowercase expiry while public #665 comment says uppercase.
Do not infer action-layout causality from different-case fixtures.

## Environment and limitations
Version via pkg-config and runtime: v3.0.17. environment.txt records compiler,
OS, library hashes/resolution and relevant env. Native configure/build settings
are retained in native-config.log and native-config.h. source-integrity.txt
compares 494 archive source/header files, zero differences; archive SHA matches
mission f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
The installed supplied library was used, not modified or rebuilt. LICENSE
(Apache-2.0), CHANGES and SECURITY.md plus published-advisories.txt retain local
published release/advisory sources; this is not a current exhaustive advisory
database assessment. No dependency changes; audit/deny not run and not required.
Build diagnostics in build.txt; commands and corrected bookkeeping error in
commands.txt. Rust build/tests/Clippy/fmt not run, outside native assignment.

No exact deadline equality tested, no scheduler guarantees, no arbitrary values,
all action orders, overflow or macro/error paths. Fractional observations can
support a coarse-clock/strictness explanation but do not establish its unique
root cause. Report compatibility only after same-byte Rust pairing; do not close
Gap based on this participating native evidence.

## 中文说明（同一范围）
本报告为参与设计者的原生单边测量，并非独立复验或兼容性证明。原公开评论在
Rust SHA ae9e28ac6c2909358b5487ca6762d363816db3eb 报告自然等待 2.5 秒后原生仍有
正向水果标签而 Rust 缺失；此处未执行 Rust，原评论附件不可读取，因此保留新
夹具的精确字节，不声称已恢复原附件。问题仍开放，需作者配对及独立集成复验。

组合布局为一条 seed 规则加两条独立读取标记；分离布局仅将 seed 的三个动作
拆开。读取也在 seed 上执行以确认立即可见。bound 对照在所有事务前增加共同
的 initcol:global=apple 规则。lower 仅将 expirevar 的 GLOBAL 改为 global，
赋值与查询仍为 GLOBAL；upper 保留大写。两种自然起始小数为 .10/.80，不改时钟，
每次读取为新事务；原始记录保留实际单调经过时间及墙钟小数。缺少正向标记只
表示普通相等规则不匹配，不单独证明物理删除。无过期基线为独立控制。

完整运行命令为在临时目录执行 ./reproduce.sh，输入路径为该目录下各个 .conf。
保留源码、可执行文件、配置、原始输出及环境；summary.txt 提供实测索引。仅用
未修改 v3.0.17 公共 API，无插桩、时钟修改、网络流量、外部存储或安全测试。
源码中小写比较仅为非侵入阅读所得，不能替代实测，也不等于 Rust 根因已确认。
先前 T1209 用小写而公开评论写大写，不能据不同大小写的夹具推断布局因果。
不声称精确截止时刻、调度保证或未测路径；本证据不能关闭差距项。

中文实测结果：共 16 次运行均成功加载，所有公开处理返回值均为 1。立即 seed 与
新事务读取均有两个 apple 标记。无论组合/分离动作、自然起始小数 .10/.80、是否
显式绑定，大写过期命名空间到 4.3 秒仍有两标记；小写在 1.8 秒有正向标记，
2.1/2.5/3.1/4.3 秒无正向标记，基线始终有。此范围内未发现动作布局差别，
大小写对照才出现差别；不据此宣称精确时钟边界或双方兼容。
