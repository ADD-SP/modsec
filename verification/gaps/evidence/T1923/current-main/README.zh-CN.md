# T-1923 集成主线上的公开夹具配对重建

这是作者参与的重跑，不是独立验证、安全放行，也不声称找回不可用的原始私有完整夹具。使用 `../paired.tar.gz` 中已保存的公开报告来源重建合成水果标签夹具；没有新建场景或访问外部目标。

## 版本与方法

- 功能前集成主线：`1e40bc75ac8961c8f5174e39a0794acd00ea228a`。
- 候选精确检查点：`cfe96a59bcfcaf11cff1d948f6c829990440a0d1`。
- 两个客户端分别从这两个精确 Rust 源码树重建。原生客户端通过已安装、未修改的 ModSecurity v3.0.17 公开 API 重建并链接（`pkg-config` 报告 3.0.17）；库 SHA-256 和工具链版本见 `toolchain.txt`。
- 原生与 Rust 客户端对两版本均使用相同物理 `labels`、`counts`、`counts-values` 配置、TSV 用例及 key 文件。两版本的 stdout/stderr 和构建 stdout/stderr 位于 `raw-results.tar.gz`；`checksums.txt` 校验报告文件。未对值/名称/消息/tag 做归一化。比较器逐字节解码消息记录及 TX 条目；原始阶段返回保留但不等同比较。
- 重跑父版本：`SHA=1e40bc75ac8961c8f5174e39a0794acd00ea228a REPOSITORY=/path/to/checkout bash verification/gaps/evidence/T1923/current-main/reproduce.sh`。
- 重跑候选：`REPOSITORY=/path/to/checkout bash verification/gaps/evidence/T1923/current-main/reproduce.sh`（默认固定候选 SHA）。
- 脚本打印临时结果目录。用 `python3 verification/gaps/evidence/T1923/current-main/compare.py <parent-results> <candidate-results>` 比较两个新运行；解压 `raw-results.tar.gz` 后可用 `compare.py <raw-dir>` 复现本文摘要。Rust 构建锁定各自版本的 Cargo.lock。旧证据的跨版本 lockfile 字节比较未沿用，因为当前主线 lockfile 已变更。

## 精确公开源码恢复

先于下方额外 66 快照矩阵，已从 `../original-public-repro.md` 的精确公开源码块在两个版本上重建并运行。输入含 35 条标签规则、9 条 count 规则和公开的 12 个事务（每个配置 36 个阶段快照）。见 `public-recovery/README.zh-CN.md`、提取/重建脚本、原始输出、比较器及校验和。MSG+TX 精确相等：父提交标签 26/36、count 36/36；候选标签 36/36、count 36/36。该结果在当前候选上直接重现了公开保留 logdata 反例。当前主线父提交已具有 count 行为；本 PR 未改计数。原始私有完整工件仍不可用。

## 观察结果

逐项精确 MSG+TX 相等情况：

| 版本 | labels | 包含 MATCHED_VAR_NAME 的 counts | 仅数值的 counts-values |
|---|---:|---:|---:|
| 功能前主线 | 46/66 | 0/66 | 66/66 |
| 候选 | 61/66 | 0/66 | 66/66 |

标签增加的 15 个一致快照限于本任务修复的保留匹配值关联。候选剩余 5 个 label 差异是 logdata 中的计数名展示（`RESPONSE_HEADERS_NAMES:regex(^X-Basket$)` 与 Rust 斜线正则拼写）；TX 在全部 66 个中一致。旧候选上的大小写变体谓词遗漏在集成主线及当前候选的这组重建输入中均未出现；此结果不归因于 T-1923，也不凭此关闭历史 Gap。

`counts` 中重建的所有数值都一致；完整记录差异属于独立的正则匹配名拼写及对应 TX 名称字段。仅值控制所有记录一致。较早主线前候选 `4796d030d07de335d6ab880f95bb4c0a9969786c` 中重建的 anchored-name count 曾观察到 Rust 0、原生 1/2；当前集成主线父提交已经呈现修正后的值，T-1923 不改计数行为。当前主线前的原始完整公开 count/case 输入和私有夹具不可用，因此保留对应 Gap，不声称历史用例精确重放或关闭；count-name 格式问题仍独立保留。

仅运行本地普通合成水果 pass/log 用例。未运行官方语料、安全/漏洞测试、插桩、干预、ABI/unsafe 探测、强制失败或外部流量。本报告为有限观察，不构成全面兼容或 §6.4 证据。
