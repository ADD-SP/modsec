# T-2172 paired suffix evidence / T-2172 后缀对照证据

This is participating author/Designer evidence, not independent verification, approval, or gap closure. Source archive: artifact `c8bbbe28-41ad-4e98-9d73-6da2d2f35f7a`, SHA-256 `4c6e0d5ce7833ff7bb260c8d0dc79526fb38326f2cc0af630bf26650a00f9872`. The full bundle (source clients, exact fixtures, ordered raw outputs, normalized results, checker and reproduction commands) is retained here. See `BEFORE-REPORT.md` and `AFTER-REPORT.md` for provenance and limitations.

该目录保存参与实现者/Designer 的对照证据，不是独立验证、批准或 Gap 关闭结论。来源归档 artifact `c8bbbe28-41ad-4e98-9d73-6da2d2f35f7a`，SHA-256 为 `4c6e0d5ce7833ff7bb260c8d0dc79526fb38326f2cc0af630bf26650a00f9872`。完整材料（源码客户端、精确夹具、有序原始输出、规范化结果、检查器和复现命令）均保存在此处。来源、方法和限制见 `BEFORE-REPORT.md` 与 `AFTER-REPORT.md`。

## Result / 结果

The measured AFTER endpoint is production checkpoint `6d3c2eb01b9f1b34061301dab24c71156a869648`; BEFORE is the actual task base `df1f3afd3ce20ed13b8778b11f9c1a025702f2bd`. Across 37 finite benign synthetic configurations, native accepted 35; Rust accepted 27 before and 34 after. Ordered agreement increased from 29/37 to 36/37 in file and text modes. The two cited public witnesses (`new-open-significant-text` and `new-open-significant-comment`) now agree. A remaining measured mismatch is `altered-lf-text`: native accepts a literal LF in the terminal tag suffix; Rust rejects it. This residual is recorded, not waived. This report is not a full compatibility claim.

测量的 AFTER 端点为生产检查点 `6d3c2eb01b9f1b34061301dab24c71156a869648`；BEFORE 为任务实际基线 `df1f3afd3ce20ed13b8778b11f9c1a025702f2bd`。在 37 组有限、无害的合成配置中，原版接受 35 组；Rust 修复前接受 27 组、修复后接受 34 组。文件和文本加载的有序行为一致率由 29/37 提升至 36/37。两个公开见证（`new-open-significant-text` 与 `new-open-significant-comment`）现在一致。仍有已测差异 `altered-lf-text`：原版接受末尾标签后缀中的字面 LF，Rust 拒绝。该差异如实保留，未豁免；本报告不代表完整兼容。

## Reproduction and scope / 复现与范围

Extract the bundle to `/tmp/t2172-pairs`, then use a clean disposable checkout of the exact AFTER SHA: `PRODUCT=/path/to/checkout bash /tmp/t2172-pairs/reproduce-after.sh`. It reuses the preserved native records; it does not repeat the native measurement. Full details, commands, allowlisted versions, raw records and normalization are documented in the reports and accompanying files. The examples are only fixed ASCII fruit-label pass/log rules. No real policy/corpus, external traffic, security testing, instrumentation, or production libmodsecurity dependency is involved.

将材料解压至 `/tmp/t2172-pairs`，并使用该 AFTER SHA 的干净临时检出：`PRODUCT=/path/to/checkout bash /tmp/t2172-pairs/reproduce-after.sh`。该脚本复用已保存的原版记录，不会重复原版测量。报告及附带文件记录了完整命令、允许采集的版本信息、原始记录和规范化方法。示例仅使用固定 ASCII 水果标签 pass/log 规则；未使用真实策略/语料、外部流量、安全测试、插桩，也未让生产引擎依赖 libmodsecurity。
