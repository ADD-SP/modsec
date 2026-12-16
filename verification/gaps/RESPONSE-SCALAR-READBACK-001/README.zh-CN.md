# RESPONSE-SCALAR-READBACK-001：响应标量投影与宿主回读

- 类别：宿主 API 投影 / 兼容性证据
- 状态：已有实现回归；已记录作者原生 phase 3/4 配对证据；独立验证待完成
- 范围：普通精确选择器 `RESPONSE_STATUS`、`RESPONSE_PROTOCOL` 及独立的 `Transaction::readback` 宿主 API。不声称接受别名。
- 实现回归：`crates/modsec/tests/status_aliases.rs`，尤其是 `scalar_response_readback_is_phase_independent_and_preserves_bytes` 和 `host_status_revision_is_after_phase_three_and_visible_to_phase_four`。
- 命令：`cargo test --locked -p modsec --test status_aliases`。

Rust 回归检查十进制状态投影、原始非 UTF-8 协议借用、已提供空值与不可用的区别、不支持别名错误、phase-3 规则投影、受支持宿主更新后的 phase-4 可见性，以及 phase 4 后不可变。这些断言仅是 Rust 实现证据，不是独立兼容性对照。

作者配对测量在未修改的 ModSecurity v3.0.17 与 Rust 中，对相同合成成功 2xx 响应和普通 pass/log 规则进行测试，分别记录 phase-3/4 规则投影及后续宿主回读。原生 API 如实描述，不伪称具有等价 Rust 宿主回读。报告附有精确命令、源文件、输入、环境及双方原始输出。独立复验仍待完成。范围不包括计数、响应媒体行为、策略、干预或流量。

## 作者配对证据

参与设计者的测量包保存在 [`evidence/`](evidence/REPORT.md)，含源文件、共享输入、原始输出、规范化比较、环境/来源完整性、命令、英文报告及中文摘要。归档 SHA-256：`96c42c2731903071aea6d20984c899c02d0e09d0e4e3ad066093a14b1e8dcab9`（40,293 字节；artifact `e18305b7-9670-4aed-9b57-2993faff5af0`）。测量 Rust 端点为 `6c277fb9a71819e3cc820b8a91dbf206b28a1928` 和 `c2cffc6ecb638ebd45d2177afcf9ea446f4c385a`，并非本次文档补充提交。四个合成用例在每个端点分别与未修改的已安装原生 v3.0.17 对比，得到 18 个相同的共同快照；这是快照比较，不是用例计数。详细报告说明 API 限制，并明确属于作者证据，不是独立验证。复现脚本及精确原始输出均已保留。仍需独立 §5.1 审查。
