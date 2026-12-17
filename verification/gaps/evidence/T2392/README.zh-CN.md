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

以上为 Designer 修复前观测，不是作者独立对照。原始输出、解码后的规范化结果、fixture、规则、源客户端、比较代码和复现脚本保存在 `before/`。报告明确列出端点、覆盖范围和遗漏。指定 Designer 完成精确 checkpoint 修复后对照后，将填入 `AFTER/`，并保留 source archive 恢复来源说明。两端使用安装的未修改 v3.0.17 和新编译客户端，不运行归档的可执行文件。

## 复现

在一次性产品源码检出上运行；脚本仅向该一次性检出复制临时 example consumer。它复用仓库中的规则/输入文件，编译 Rust 源码及新的 C++ 客户端，输出带端点标识的原始及规范化结果。使用 `before/reproduce.sh` 和修复后报告中的端点精确命令。此复现不运行安全测试套件或场景。

## 实现及验证范围

产品变更在 `crates/modsec/src/evaluate.rs`。实现通过现有安全 collection-index wrapper 获得原生顺序，再重排索引，并将头字段名和值保持为配对。不会改变请求处理、计数、method、chain/multiMatch、传输、FFI 声明、native bridge 或 foreign contract。现有分组集成二进制 `early_response_headers` 增加精确 894103 断言、顺序/无关标签用例、锚定及字面控制、空值区别，并保留原谓词回归。

发布 head §6.4 需覆盖的调用可达对象清单：`evaluate::native_ordered_matches` / `native_order_indices`（安全内部函数）→ `variables::collection_indices`（安全 wrapper）→ `header_bridge::ffi::header_indices` → 现有 `unsafe extern "C" modsec_header_indices` 声明及调用块 → 现有 C++ `modsec_header_indices` 实现。header-index FFI contract 及实现均未改变，但间接可达性仍需审查。未新增 unsafe 代码或依赖。合并前须在已发布精确 head 上附独立安全证据。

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
