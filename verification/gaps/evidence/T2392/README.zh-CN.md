# T-2392 响应模式选择器名称/值关联证据

本目录汇总公开的最小复现和指定 Designer 按端点分别记录的修复前/后证据。范围仅限有限、普通、合成标签的 pass/log 一致性；不代表完整兼容性、安全放行或 Gap 已关闭。

## 公开来源与精确最小输入

来源为公开 PR #962 讨论项 `7806780152`；该评论最初测试的产品端点为 `cb0e348d8cd89a7eb1b8e73a1fb728aab62155e5`。公开对照运行于当时集成产品检出 `6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21`；二者端点不同。公开 fenced rule 已从 PR 讨论逐页检索并保存在 `before/public.conf`，其哈希见 `before/input-hashes.json`：

```apache
SecRuleEngine On
SecRule RESPONSE_HEADERS:/^X-.*$/ "@rx .*" "id:894103,phase:1,pass,log,msg:'p1s3',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s3',setvar:TX.p1s3=%{MATCHED_VAR},setvar:TX.p1s3n=%{MATCHED_VAR_NAME}"
```

精确有序标签为 `x-crate=fig`、`X-Other=guava`、`X-Crate=apricot`。公开评论未指定历史文件字节或 inode 连续性；本任务不声称拥有历史完整 fixture/client，也不推断未说明的执行事实。修复前报告 `before/REPORT.md` 明确记录所采用的方法、请求、阶段、响应元数据、版本、哈希和限制。修复前 source-only archive 的 SHA-256 为 `ccb7912fe7d71ff8b861547ce3f7ae00abb0133178f3a820a692feaf70215ce1`。

## 结果与解释

参与任务的 Designer 修复前报告记录 216 个快照（24 个规则/输入组合 × 3 次新事务 × phase 1/2/3）：171 相同、45 不同。其原生公开最小输入观测到 retained logdata `RESPONSE_HEADERS:X-Other=guava`、`TX.p1s3=guava`、`TX.p1s3n=RESPONSE_HEADERS:X-Other`；此前 Rust 行为使用 apricot。原生端在反序、改变无关标签以及相同拼写对照中也选择 guava。窄锚定、字面选择和 `@streq apricot` 情况一致；全新空输入无消息/TX。公开 #962 最小反例与独立 #923 谓词对照区分；修复前后者一致。

以上为 Designer 修复前观测，不是作者独立对照。原先在 `3c9ff79853d712987c59b899a3fa10cb51d0e03b` 的 AFTER 保留于 `after/`。审查后，Designer 在精确生产 checkpoint `b28c4b48d7a7fe96c8a82740b2fb8a00e36da01d` 重新执行 Rust AFTER 测量；报告及原始/规范化记录保存在 `after-final/AFTER-REPORT.md`。此端点对应当前已发布 head 的生产 checkpoint。该测量复用已保存的 native 观察和经哈希核验的共享输入；没有重复 native/BEFORE 对照。AFTER 标准快照216/216与 native 一致；原 #923 最小控制仍18/18一致。精确公开混合标签用例的 TX 和 retained logdata 均选中与 native 相同的物理 occurrence。反序、更改最后值、重复相同拼写、修改无关标签、锚定/字面/先前谓词、全新空输入对照均保留实测结果。比较有序消息字段/tags 和 TX 存在性/字节。完整端点范围见 `after-final/AFTER-REPORT.md`。

最终 AFTER source-only archive 哈希为 `22ea3c2db207b530d6bf033c3251c6727434b03d20e2ec95ace676997b1f7f40`；报告确认归档 fixture 哈希一致，但因 scratch 恢复后路径/inode 改变，明确不声称历史 inode/clone 连续性。归档保留原 BEFORE/native 原始观测；最终 AFTER 没有重复 BEFORE/native 测量。最终 AFTER 原始输出、规范化记录、规则、源客户端、比较/校验代码、命令、版本和日志保存在 `after-final/`。两端均用安装的未修改 v3.0.17 和新编译客户端，不运行归档可执行文件。这些是参与实现者证据，不是独立审查、§6.4 安全结论或验收。

较早的 `after/` 端点仅作溯源保留，已由 `after-final/` 取代；后者报告核验端点为 `b28c4b48d7a7fe96c8a82740b2fb8a00e36da01d`。最终 AFTER 只重跑 Rust，并与记录中的同版本 native 输出及完全相同输入比较。合并证据时仍明确区分 BEFORE/native 与 AFTER 源端点，不声称历史 inode 连续性。

## 复现

在一次性产品源码检出上运行；脚本仅向该一次性检出复制临时 example consumer。它复用仓库中的规则/输入文件，编译 Rust 源码及新的 C++ 客户端，输出带端点标识的原始及规范化结果。使用 `before/reproduce.sh`、`after/reproduce-after.sh` 及各自报告中的端点精确命令。修复前比较明确检查原差异；修复后比较检查完整有序记录相同。此复现不运行安全测试套件或场景。

## 实现及验证范围

产品变更在 `crates/modsec/src/evaluate.rs`。实现通过现有安全 collection-index wrapper 获得原生顺序，再重排索引，并将头字段名和值保持为配对。不会改变请求处理、计数、method、chain/multiMatch、传输、FFI 声明、native bridge 或 foreign contract。现有分组集成二进制 `early_response_headers` 增加精确 894103 断言、顺序/无关标签用例、锚定及字面控制、空值区别，并保留原谓词回归。

Designer 对 `[0,2,1]` 及 index-1 完整名称/值配对的有限源码解释见 [`MECHANISM.md`](MECHANISM.md)；它明确属于源码推导，不是跨平台 unordered-map 顺序保证，也不能替代实测对照。

§6.4 可达对象清单：`evaluate::native_ordered_matches` / `native_order_indices`（安全内部函数）→ `variables::collection_indices`（安全 wrapper）→ `header_bridge::ffi::header_indices`（`crates/modsec/src/header_bridge.rs` 的 typed generated CXX bridge declaration/adaptation）→ generated CXX glue 与现有 C++ helper。当前源码不是历史 `unsafe extern "C" modsec_header_indices` 声明；实际 typed contract 为 `header_indices(bytes: &[u8], offsets: &[usize], indices: Vec<usize>) -> HeaderOrder`。安全消费者 `variables::{header_indices,headers,header_names}` 也间接受影响。bridge 和 foreign contract 未变，但可达性受影响。没有新增 unsafe 代码或依赖。较早的逐对象独立报告（讨论项 `7807849136`）是历史报告，明确指向 `d0c10db33a5bec3968a76e94a72ff65ee57473c2`，不能单独作为后续文档 head 的证据。其替代报告（讨论项 `7808048388`）明确核验当时发布的精确 head `8669df97b8a84a7a29bbf6c13554735717dadcb7`，记录适用清单与局限。报告仅适用于其明确列出的端点，不作对未来 `HEAD` 的自指声明。

作者当前记录的命令和结果（revision `032ce3ab83de69178ffec34584120fe6fccd62cb`、锁定依赖、继承 Cargo 设置）：

| 检查 | 命令 | 结果 |
|---|---|---|
| 变更范围集成测试 | `cargo test -p modsec --test early_response_headers --locked` | 90 通过，0 失败 |
| §2.1 回归 | `cargo test -p modsec --test phase1 three_independent_transactions --locked` | 1 通过；测试覆盖 `/example` 上 GET/POST 拒绝/GET，rule 1001/status 403 |
| 构建 | `cargo build -p modsec --locked` | 通过 |
| Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | 通过 |
| 格式 | `cargo +nightly fmt --all -- --check` | rustfmt 修复后通过 |
| Workspace | `cargo test --workspace --locked` | 因 `target_exclusions::compiled_selectors_apply_exclusions_to_borrowed_candidates` 停止；在 task base `6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21` 独立复现，断言 `Compiled::new("REQUEST_HEADERS|!REQUEST_HEADERS:/[/").is_err()`。此无关基线失败不在本任务范围。 |

不链接生产 libmodsecurity；仅使用安装的原生参考实现执行隔离对照。不调用 intervention、不发流量、不使用凭证/真实策略，不运行安全测试、插桩、随机或完整套件。
