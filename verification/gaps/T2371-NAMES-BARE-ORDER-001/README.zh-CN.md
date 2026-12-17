# T2371-NAMES-BARE-ORDER-001 — 普通裸名称顺序

状态：**部分处理；精确 head 的配对 AFTER 和独立 Safety 证据仍未完成。**范围为普通裸 `ARGS_NAMES`、`ARGS_GET_NAMES`、`ARGS_POST_NAMES`，不含链和 `multiMatch`。本文不声称与 ModSecurity 整体兼容。

## 公开反例与来源

来源：公开 PR [#1105](https://github.com/ADD-SP/modsec/pull/1105) 的完整评论 **7806289147**。评论明确给出以下配置（SHA-256 `145d0facc17bd75ed05f12f5243e25b98ec1de6d076ca8784ccab9d01b3cc6fc`）：

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecAuditEngine Off
SecAction "id:237170,phase:1,pass,nolog,setvar:tx.hits=0,setvar:tx.saved=empty,setvar:tx.trace=seed"
SecRule ARGS_NAMES "@rx ^(nectarine|nashi)$" "id:237171,phase:2,pass,log,t:none,msg:fruit,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.hits=+1,setvar:tx.saved=%{MATCHED_VAR_NAME},setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}"
SecRule TX:hits "@ge 0" "id:237172,phase:3,pass,log,msg:later,logdata:'%{TX.hits}|%{TX.saved}|%{TX.trace}'"
```

主请求为 `GET /grove?nectarine=pear&nashi=fig&nectarine=plum`，空 body；镜像为 `GET /grove?nashi=plum&nectarine=pear&nashi=fig`。公开评论报告双方各有三次效果和一条 phase-2 fruit 消息。主请求中，原版 v3.0.17 保留 `ARGS_NAMES:nashi`，trace 为 `seed/ARGS_NAMES:nectarine/ARGS_NAMES:nectarine/ARGS_NAMES:nashi`；该评论所测集成主线版本的 Rust 保留 `ARGS_NAMES:nectarine`，trace 为 `seed/ARGS_NAMES:nectarine/ARGS_NAMES:nashi/ARGS_NAMES:nectarine`。镜像中保留名称相反（native `nectarine`、Rust `nashi`）。不同名称和负向控制一致。评论还记载普通 GET 名称、POST 名称、query/form 组合及 phase 变化；这些有限结果不是本提交的独立证据。

此处保存评论中的确切规则文本和 URI。评论未附历史原始 stdout 文件或全部历史物理输入字节；本文不重建或冒充存档原始观测，也不推断未注明的事实。不使用私有 artifact、归档可执行文件或 inode 连续性声明。

## 实现与检查

任务共同基线为 `6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21`，已发布 #1154 head 为 `41a41a5708fef3a8d60762824d67931f350701bb`。该 head 通过 drain/替换 `leaf_matched_contexts` 来分组。修复版本 `f38bfed067c618980611e9c047695ea06f64f7f3` 改为从引用视图派生单一 match context，并保留原成功物理出现项向量及其拼写、重复数和顺序，供后续 metadata 投影使用。动作调度仍使用单独的候选引用视图。未改 CXX adapter contract 或 FFI 源码。

已记录检查：

| 命令 | 端点/配置 | 结果 |
|---|---|---|
| `cargo test -p modsec --test request_fields --locked` | task worktree `f38bfed067c618980611e9c047695ea06f64f7f3`，普通锁定 workspace | 148 项通过 |
| `cargo test -p modsec --test phase1 --locked three_independent_transactions` | 同一 task worktree | 1 项通过；原 GET/POST/GET、规则 1001/状态 403 回归 |
| `cargo clippy -p modsec --all-targets --locked -- -D warnings` | `f38bfed067c618980611e9c047695ea06f64f7f3` | 通过 |
| `cargo +nightly fmt --all -- --check` | `f38bfed067c618980611e9c047695ea06f64f7f3` | 通过 |
| clean `cargo build --locked -p modsec` 与 `cargo test --locked -p modsec --test request_fields` | clean 容器检出 `41a41a5708fef3a8d60762824d67931f350701bb`，仅以 `f38bfed067c618980611e9c047695ea06f64f7f3` 中的 `evaluate.rs` 覆盖（SHA-256 `daf09358e28e26f4a744ca07e47a914776e2da8b106729f0fb14a914950e9782`） | 构建通过；148 项通过 |

task worktree 上的 `cargo test --workspace --locked` 执行后失败于无关既存断言 `target_update::target_exclusions::compiled_selectors_apply_exclusions_to_borrowed_candidates`：`Compiled::new("REQUEST_HEADERS|!REQUEST_HEADERS:/[/").is_err()`。在 clean 的未修改 `41a41a5708fef3a8d60762824d67931f350701bb` checkout 恢复 evaluator 后，单独运行该测试也失败，确认此问题早于本变更。该失败命令不支持其他 workspace 结论。

没有针对 `f38bfed067c618980611e9c047695ea06f64f7f3` 的 native 配对 AFTER。指定 Designer 因其当前任务禁止重复配对而拒绝执行；其 source 架构评估不是行为证据。上文公开测量仅针对较早集成主线端点，不是本代码端点。

## 可达性与 §6.4 范围

本变更不再重排传入 `plural_metadata_match` → `variables::collection_indices` → `header_bridge::ffi::header_indices` 的物理 metadata 向量；现有 bridge 仍可达，源码检查显示输入顺序保持不变。安全 wrapper 是中间层，不是 unsafe 对象。本变更未修改 bridge 声明/实现，但 evaluator 路径仍间接到达项目自有 unsafe CXX 声明。先前证据明确认为对象级完整评估不足；本文不声称已在当前 head 完成独立 §6.4 结论。合并前仍需当前 head 的 Safety 评估。

排除项：slash 选择器、请求计数、ByMsg、响应变量、method-target 组合、链、`multiMatch`、更广泛的功能兼容，以及一般性模拟 native dictionary 顺序的主张。独立的 #1150 / T2421 plural-copy 案例不由本变更解决。
