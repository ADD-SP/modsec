# Ordinary audit-default measurement / 普通审计默认值测量

## Scope (English)

This archive preserves the participating Designer's BEFORE paired measurements at task base `744339cd8fa68411fada54b3e7f713096baa0a3f`; it is not independent verification. See `REPORT.md`, `versions.txt`, `inputs.sha256`, and `reproduce.sh` for full scope, versions, raw/normalized results, and reproduction. The same 84 physical ordinary synthetic fruit-label pass/log rule files were run through Rust and unmodified ModSecurity v3.0.17 public APIs. There were 756 paired retained-record phase observations and 3,024 scoped assertions. No difference was found in ordered native-compatible retention, callback delivery, or rendered H record IDs. Twenty cases differ only in a retained audit annotation; that annotation does not establish host audit selection/delivery. Audit sinks were disabled, so native selected-audit outcome is unavailable; Rust audit sections were also unavailable. No production change is justified by this evidence; no AFTER run or compatibility claim is made. Four legacy-message-channel differences are reported separately. This does not claim general compatibility.

No §6.4 unsafe objects are affected: no production code changed. No public counterexample PR was cited. The archive is retained as supplied; its reproduction instructions must be followed only in an authorized isolated environment.

## 范围（中文）

本目录保存 Designer 参与者在任务基线 `744339cd8fa68411fada54b3e7f713096baa0a3f` 上完成的 BEFORE 配对测量；这不是独立验证。完整范围、版本、原始及规范化结果和复现方法见 `REPORT.md`、`versions.txt`、`inputs.sha256` 与 `reproduce.sh`。相同的 84 个普通合成水果标签 pass/log 规则文件，分别通过 Rust 与未修改的 ModSecurity v3.0.17 公共 API 执行。共观察 756 组保留记录阶段结果及 3,024 项范围内断言。原生兼容的有序保留、回调交付和 H 格式渲染记录 ID 未发现差异。20 个用例只有保留记录中的审计注释不同；该注释不能证明宿主审计选择或交付存在差异。审计 sink 已关闭，因此原生审计选择结果不可用；Rust 审计区段也不可用。该证据不支持生产代码修改；未执行 AFTER 测量，也不作兼容性声明。另有 4 个旧消息通道差异，单独报告。此测量不代表一般兼容性。

未修改生产代码，因此不影响 §6.4 unsafe 对象。没有引用公开反例 PR。归档按原样保留；仅可在获准的隔离环境中依照复现说明操作。
