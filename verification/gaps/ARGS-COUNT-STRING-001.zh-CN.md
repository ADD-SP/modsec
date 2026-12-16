# ARGS-COUNT-STRING-001 — 对受支持集合计数执行普通字节比较

状态：已部分实现；作者侧定向回归通过。原生参照证据由参与设计者测量，并非独立审查。范围仅包括普通 `@streq`、`@contains` 与十进制整体计数或字面键计数：普通 `ARGS`/`ARGS_GET`/`ARGS_POST`、`ARGS_NAMES`，以及实测阶段的 `RESPONSE_HEADERS`/`RESPONSE_HEADERS_NAMES`。

## 反例与根因

`evidence/t1558-native/` 中固定的合成矩阵使用未经修改的 ModSecurity v3.0.17 公共 API。它加载相同的独立规则文件，通过同一编译规则集处理 24 个事务，每个事务状态全新。原生实现接受并执行 672 条规则（5,376 次规则/事务求值）。保留精确有序命中与未命中、日志 ID 与事务关联、`msg=pear`、`data=plum` 及集合回读；检查器通过。关键反例是原生接受 `&ARGS @streq 2` 和 `&ARGS_NAMES @streq 1`，并区分匹配计数与不匹配计数。

修复前，Rust 编译器在共享的编译期 family admission guard 拒绝这些集合计数族上的普通字符串谓词；既有 `@streq` 拒绝断言记录了该行为。根因是共享的编译期 family/operator 准入 guard，而非计数计算：求值已产生十进制字节。本次仅新增实测族上的 `@streq` 与 `@contains`；既有请求头字符串支持（包括其更广操作符集）和 TX 计数仍走原路径，数值行为不变。

## 复现与证据

精确隔离构建/运行命令、事务阶段映射、输入语义和范围见 `evidence/t1558-native/README.en.md` 与 `.zh.md`。保留 `native.cpp`、三个配置、`transactions.tsv`、`rules.tsv`、预期结果、原始 stdout/stderr 及 `check.py`。在文档所述 ModSecurity 3.0.17 环境重跑时不得覆盖原始结果。原始制品为 `T1558-native-count-string-evidence-final.json`，SHA-256：`074001353b73f020ad8a4fa24f62b1537c0a0a54dcc7f65a30cdd3176425ef3b`。

Rust 修复前源码为 `git show 1853a6a^:crates/modsec/src/compile.rs`；原有 `&ARGS @streq 2` 拒绝测试保留其源码观察。新增 Rust 集成回放 `t1558_native_physical_configs_and_transactions_replay_on_rust` 读取与原生测量完全相同的 `args-get.conf`、`args-post.conf`、`response.conf`、`transactions.tsv`、`native-expected.tsv`，加载三份真实配置，并比较 24 组模式/用例下 Rust 公共消息 ID 的顺序（含命中与未命中）。在 `b57f04f2fcec9c751c5c74db4d3af7d372d3d1c2` 运行 `cargo test -p modsec --test request_count --locked`（14/14）与 `cargo test -p modsec --test transaction_readback --locked`（11/11）通过；修复前后 Rust 回放原始输出保存在 `evidence/t1558-native/rust-results/`：使用 `1853a6a^` 的旧 `compile.rs` 时，相同夹具消费者在配置加载处失败；恢复窄范围实现后 1/1 通过。回放还断言所有 pass/log 消息的 `pear`/`plum` 值，并读取 GET/POST 的参数集合多重性；由于公开 `Transaction::readback` 不支持响应头选择器，不声称 Rust 响应头计数回读。专门回放为 1/1。原回归保留真实命中 `Deny` ID 和未命中 `Continue` 断言；请求头/TX 独立覆盖仍在。

## 影响与明确限制

这是窄范围的谓词加载兼容性增量，不代表支持正则、新开放的参数/响应族上的其他字符串操作符、非字面键、任意集合族、请求头或 `TX` 新行为、数值操作符扩展、转换/宏、混合 query+form 语义或未测阶段/操作数。未知族及不支持名称的拒绝控制仍保留。原生 stderr 含正常的匹配日志警告，按原样保存；不得将 stderr 为空作为通过条件。未使用网络、插桩、过滤或干预。原生矩阵是参与式证据而非独立验证，不能证明普遍兼容性。

## T-1579 后续测量

### 原生观测与范围

参与设计者的测量（非独立验证）保存在 `evidence/t1579-native-five/`；制品回执 `4554ff09-a6e6-4e6a-8176-5a38ef343288`，SHA-256 `906e280cd9613f35da8f07de7085249bb8ddac5d9c3d797f6053876dba682d57`。未修改的 ModSecurity v3.0.17 公共客户端加载三个配置（共 2,072 条规则），执行 24 个模式/用例新事务，共 16,576 次规则评估。测试的 70 个模式/变量族/操作符组均包含命中和未命中。保存了实际配置、普通事务输入、有序 ID 预期、原始 stdout/stderr、覆盖矩阵、版本/构建命令及双语测量说明。测试族仅为 `ARGS`、`ARGS_GET`、`ARGS_POST`、`ARGS_NAMES`、`ARGS_GET_NAMES`、`ARGS_POST_NAMES`、`RESPONSE_HEADERS` 和 `RESPONSE_HEADERS_NAMES`，且仅限此前测量的阶段。选择器覆盖整体、字面键 `fruit`、空字面键和缺失键；计数包括 0、1、2、10，查询/表单/响应输入，空值、缺失/存在空项及新事务。

实测语义限制本次扩展：`@beginsWith` 检查十进制前缀；`@endsWith` 检查后缀；`@containsWord` 将十进制数字视作边界（因此操作数 `0` 和 `1` 均匹配 `10`）；`@strmatch` 是字面子串，不是 glob；`@within` 检查十进制候选是否包含于操作数。简化物理用例 `&ARGS` 操作数 `1` 在计数 1 命中全部五项；计数 10 仅命中 beginsWith/containsWord/strmatch；计数 0 和 2 均不命中。所有选择器均通过公开接口观测十进制 `MATCHED_VAR` 文本 0/1/2/10。不得推断一般单词边界或 glob 行为。

### Rust 精确重放前后对照

在 Rust 基线 `de9694fc1934a6013f7a536ad91451a98eb958bc`，使用相同新增集成测试和物理夹具运行完整重放：`cargo test -p modsec --test request_count --locked t1579_native_five_operator_physical_matrix_replays_on_rust` 在加载第 3 行失败（`request header count supports numeric and ordinary string operators`）；原始结果见 `evidence/t1579-native-five/rust-before.txt`。实现版本上，`t1579_native_five_operator_physical_matrix_replays_on_rust` 与 `t1579_native_minimal_distinguishing_counts_and_decimal_text_replay` 均通过，对比全部有序公开消息 ID、标记 `pear`、固定数据 `plum` 和区分性十进制日志数据 `1`/`10`；原始结果见 `rust-after.txt`。测试命令：`cargo test -p modsec --test request_count --locked t1579_native_`。每个模式编译一次配置，每个用例创建新 Rust 事务。

根因是既有编译期参数/响应标签变量族操作符准入门；执行阶段已能生成十进制字节。本次仅在已准入族上添加五种实测普通字符串操作符。请求头和 TX 准入分支、数值匹配、转换、未知操作符错误及正则排除均保持不变。参与者证据仅限保存的纯 fruit/十进制矩阵，不是独立审查、普遍兼容结论，也不覆盖未测阶段、查询与表单混合、宏/转换、非字面键或其他变量族。未使用网络、插桩、干预、策略、过滤或漏洞测试。精确命令、环境和限制见双语证据说明。
