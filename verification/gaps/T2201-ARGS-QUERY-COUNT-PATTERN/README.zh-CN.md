# ARGS_GET 名称模式选中成员计数差异（T-2201）

- **类别：** 兼容性行为
- **状态：** PR #1068 已实现筛选计数值和计数元数据修正；精确配对 GET 证据显示这两个测试对照一致。结论仅限此范围，继承的 T-2199 workspace 回归仍存在。
- **发现：** 公共 PR #1040 评论 #7797524719；任务基线 `7f4af0d951bcc483472c7a8b067d15ef70ee73d9`。
- **范围：** 对受支持的斜杠分隔正向名称模式选中的普通 `ARGS_GET` 成员进行计数。本记录独立于候选选择记录 `ARGS-GET-NAMED-PATTERN-001` 和查询模式效果记录 `ARGS-QUERY-NAME-PATTERN-001`，不关闭其中的剩余问题。
- **修复：** PR #1068 初始提交 `07ae8c054718b0d07f0fbc627a0708c2c785f4d0` 将选中成员计数委托给既有选择器语义，并保留字面量及整个集合计数路径。Rust 回归测试位于分组后的 `request_count` 测试目标。

## 反例与对照

原始公共计数规则为 `&ARGS_GET:/^hamper_ @eq 2`；精确规则和输入保存在 `fixtures/count.conf`、`fixtures/original.tsv`，公共正文保存在 `public-comment.md`。Designer 以源码构建的 BEFORE 测量中，原生端触发计数日志 219330，Rust 未触发；字面量对照两端均产生 219331。目录保留重复匹配键、不同匹配键、缺失/单值/空值、无关名称、字面量和整个集合对照、改名普通模式及预处理用例，以及原始有序观测。BEFORE 时 Rust 模式计数不匹配（例如重复键为 0，原生为 2），字面量与整个集合对照一致。具体范围、命令见 `REPORT.md`、`before/`、清单及构建和版本记录。

参与实现的 Designer 初次 AFTER 提交 `07ae8c054718b0d07f0fbc627a0708c2c785f4d0` 数值计数和回读一致，但完整 OBS 仅 3/5 一致，因为 `MATCHED_VAR_NAME` 使用斜杠表示而非原生 `regex(...)` 文本。随后修复了计数专用元数据投影。在精确修订版 `6e00315210c26c17456fa6aae3f47fc9fd337369`，Designer 仅重跑两个受影响模式夹具并复用保留的原生观测；报告每项均 26/26 完整有序 OBS 一致，包括后续 `TX.saved` 回读。完整源码/原始配对包为 artifact `62ee3304-94a9-467f-9d9b-315c6c41bff8`，SHA-256 `726d065b8e714135659fe88825655fa5949f44746220d63498fdaceb2dd9b0cd`；见 `METADATA-AFTER-REPORT.md`、`metadata-after/` 和清单。本结果为参与实现者证据，不声称重跑原生端，不外推至未测 GET/POST 行为，也不声称跨轮次物理 inode 连续。最终 PR head `7e96c4d2d7ab369e5bfec688346fadba6211a670` 与测量的 `6e00315` 仅有格式空白差异；精确关系和独立检查见 `FINAL-HEAD-RELATION.md`。

## 证据与复现

BEFORE 源码包 SHA-256：`8f2b3801ce9b436f215b9837906a0911c9ed04ce56b34528495ea9bedeb45c79`。此目录保留源码、夹具、原始输出和报告。`reproduce.sh` 记录源码构建客户端及相同规则/输入路径。`versions.txt`、`native-features.txt` 记录未修改的公开 v3.0.17 引擎。本比较仅使用隔离的有限合成果标签输入。该测量由参与实现者执行，并非独立验证。获得并持久保存 AFTER 证据后，再请求增量审查。继承的 T-2199 回归或本记录的元数据差异仍存在时，不请求合并。

## 关联与限制

已在 `ARGS-GET-NAMED-PATTERN-001.md` 和 `ARGS-QUERY-NAME-PATTERN-001.md` 中互相引用；模式计数是独立的计数差异，不关闭其他残留。此处不涵盖候选效果、目标修改、组合名称、链更新、任意正则行为，也不声称一般兼容性。独立的 T-2199 `message_named_args_target_retains_added_candidate_metadata` 回归仍存在，本次未修改。
