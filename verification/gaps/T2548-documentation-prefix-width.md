# T2548 — explicit documentation IPv6 full-width initialization

- Category: semantic difference; status: fixed, pending independent verification.
- Discovery: public #1223 comment #7819738114 at main
  `38e263ebe1d25c0c4ece2cc1f01225ca5fb36467`.
- New original reproduction: `2eeabec627cc0abfd80c99859902b1dd18b4c5ad`.
- Minimal input: `SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Label "@ipMatch 2001:db8::1/128" "id:854411,phase:1,pass,log,msg:'prefix'"\n`.
- Expected/actual reference: v3.0.17 initializer false, public load rejected.
  Baseline Rust: initializer true, public load accepted. Fixing tree: both false.
- Scope/root cause: IPv6 explicit parsed length 128 retains slash suffix in
  upstream TreeAddIP, unlike plain literals or shorter prefixes.
- Permanent cases, clients, commands, raw old/new observations, original artifact
  reference, provenance and limits:
  [versioned evidence](../documentation-prefix-width/README.md).
- Durable grouped regressions:
  `label_semantics::ip_match::explicit_ipv6_full_width_initialization_and_public_admission`,
  `label_semantics::ip_match::failed_full_width_initialization_keeps_only_preceding_entries`
  (second requires verification-components); existing plain-literal match assertions
  remain, with the former full-width success expectation corrected to actual native
  rejection. #1223 component evaluation after failure remains distinct from admission.
- Fix revision: Git commit introducing this record. No official originals used.
  Leave open until independent verification of the integrated fixing revision.

## 中文

语义差异，已修复但待独立复验。原发现、新复现版本和最小规则见上文。
上游初始化失败且公开加载拒绝，基线 Rust 两者成功，修复后两者失败。
原因是上游显式 IPv6 长度 128 保留斜杠后缀；无后缀及短前缀不受影响。
证据目录永久保留旧/新原始结果、客户端、命令、版本及限制。
分组回归覆盖公开加载、组件初始化和失败前状态保留，不混淆组件求值与加载。
未运行官方原始测试；集成修复版本独立复验前不关闭。
