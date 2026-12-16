# ARGS-COUNT-STRING-001 — 对受支持集合计数执行普通字节比较

状态：已部分实现；作者侧定向回归通过。原生参照证据由参与设计者测量，并非独立审查。范围仅包括普通 `@streq`、`@contains` 与十进制整体计数或字面键计数：普通 `ARGS`/`ARGS_GET`/`ARGS_POST`、`ARGS_NAMES`，以及实测阶段的 `RESPONSE_HEADERS`/`RESPONSE_HEADERS_NAMES`。

## 反例与根因

`evidence/t1558-native/` 中固定的合成矩阵使用未经修改的 ModSecurity v3.0.17 公共 API。它加载相同的独立规则文件，通过同一编译规则集处理 24 个事务，每个事务状态全新。原生实现接受并执行 672 条规则（5,376 次规则/事务求值）。保留精确有序命中与未命中、日志 ID 与事务关联、`msg=pear`、`data=plum` 及集合回读；检查器通过。关键反例是原生接受 `&ARGS @streq 2` 和 `&ARGS_NAMES @streq 1`，并区分匹配计数与不匹配计数。

修复前，Rust 编译器在共享的编译期 family admission guard 拒绝这些集合计数族上的普通字符串谓词；既有 `@streq` 拒绝断言记录了该行为。根因是准入策略过窄，而非无法表示十进制计数：计数求值已产生十进制字节，数值比较也已使用它们。本次仅开放实测的族与操作符组合，不改变计数计算。

## 复现与证据

精确隔离构建/运行命令、事务阶段映射、输入语义和范围见 `evidence/t1558-native/README.en.md` 与 `.zh.md`。保留 `native.cpp`、三个配置、`transactions.tsv`、`rules.tsv`、预期结果、原始 stdout/stderr 及 `check.py`。在文档所述 ModSecurity 3.0.17 环境重跑时不得覆盖原始结果。原始制品为 `T1558-native-count-string-evidence-final.json`，SHA-256：`074001353b73f020ad8a4fa24f62b1537c0a0a54dcc7f65a30cdd3176425ef3b`。

Rust 修复前源码为实现提交父版本：`git show 1853a6a^:crates/modsec/src/compile.rs`；其测试预期 `&ARGS @streq 2` 加载失败。修复后的定向回归命令为 `cargo test -p modsec --test request_count`；测试源码和 PR/CI 记录保留完整命令及结果。回归现在同时断言真实命中 `Deny` ID 与未命中 `Continue`，而非仅断言能够加载。原请求头数值测试和独立事务回读套件仍保留。

## 影响与明确限制

这是窄范围的谓词加载兼容性增量，不代表支持正则、非字面键、任意集合族、请求头、`TX`、数值操作符扩展、转换/宏、混合 query+form 语义或未测阶段/操作数。未知族及不支持名称的拒绝控制仍保留。原生 stderr 含正常的匹配日志警告，按原样保存；不得将 stderr 为空作为通过条件。未使用网络、插桩、过滤或干预。原生矩阵是参与式证据而非独立验证，不能证明普遍兼容性。
