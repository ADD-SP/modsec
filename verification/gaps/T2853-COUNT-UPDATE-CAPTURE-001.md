# T2853-COUNT-UPDATE-CAPTURE-001

- Category: semantic difference in newly admitted functionality; status OPEN.
- Observed source: `bba4455751e385119bc05f117692f0e76ff2ca66`.
- Scope: positive ARGS/ARGS_GET/ARGS_POST counts followed by appended ordinary
  argument targets with capture. Source example:
  `verification/count-target-updates/captures/inputs/Msg-ARGS-capture.conf`.
- Minimal phenomenon: `&ARGS @rx ^(.*)$`, ByMsg addition `ARGS:/^basket/`, URI
  `/?BaSkEt=one`. Native actions see original count capture then appended
  value capture; subsequent TX snapshot is `one~one`. First admitted Rust
  implementation instead reused original count capture (`1~1`).
- Full failing source/input and raw pairs: artifact
  `44064b63-d90e-40cc-ae71-e4d52ef5f00c`. That package also contains unrelated
  bare ByTag grammar probe failures; those are not capture counterexamples.
- Root cause: generic RequestVariables retained the first successful capture
  for this new count/value union; action replay lacked per-candidate capture
  publication. Preserve each owned transformed subject and ranges, then publish
  in selector-local action traversal, retaining its final successful snapshot.
- Author repair: `ec74c6bf176423cc7eee027b3adfad8cd050644d`.
  Permanent grouped regression: `request_count::target_updates`, including
  capture for all three supported directives, six count shapes, query/form,
  duplicates, empty and missing members. Raw fixed evidence artifact
  `9c74ae8f-11fe-48f6-b8e6-00513b24c27e`.
- Reproduce: `OUT=/tmp/t2853-paired bash verification/count-target-updates/reproduce.sh`;
  targeted regression: `cargo test -p modsec --test request_count --locked count_target_updates`.
- Parent: T2838-COUNT-TARGET-UPDATE-001. This is not the independent standalone
  TX-count capture gap; no TXCount production arm is changed.
- Closure held until merged repair and independent applicable verification.

## 中文摘要

新接纳的参数计数加普通附加目标在 capture 下重用了第一个计数捕获，
而原版按每个成功候选发布捕获。固定反例、双方原始结果及重放命令如上。
修复将拥有存储的转换后输入与捕获范围配对，按目标局部动作次序发布并保留最终成功捕获。
永久回归覆盖三个指令、六种计数形态、query/form、重复/空/缺失成员。
这与独立的 TX 计数捕获差异不同；独立复验及修复合入前保持 OPEN。
