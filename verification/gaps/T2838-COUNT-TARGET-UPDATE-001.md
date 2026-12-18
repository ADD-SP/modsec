# T2838-COUNT-TARGET-UPDATE-001

- Category: missing functionality; status OPEN.
- Observed repair checkpoint: `67448a131d21fb960dfb8f6996001227701e7f84`.
- Scope: original T-2794 ARGS/ARGS_GET/ARGS_POST count fixtures with a ByMsg
  appended target. Once the earlier @rx count-admission error is removed,
  compilation still rejects the count target update: `message target update
  matched a rule with unsupported target form`. Pristine v3.0.17 accepts.
- Not a regression of an accepted rule: baseline rejected earlier at operator
  admission. Root cause is separate target-update lowering, not @rx admission.
  No target-update arm is changed by T-2838; standalone original count admission
  is repaired. Related T-2816 target-update work may need coordination.
- Exact unmodified original example copied to
  `verification/regex-count-admission/exploratory/updated-count.conf` with both
  raw observations. Run the ordinary clients with URI `/?fruit=one`.
- Full replay job `job-0000000000004932`: 48 prior pairs / 12 differences,
  all count-update cases; artifact `77297205-4f53-404a-bcf2-7162868639ad`.
  Other 36 prior fixture pairs show zero differences. Original fixtures are not
  edited or removed; the failure is retained, not declared passing.
- Fix, permanent passing regression and independent verification: HELD.

## T-2853 author repair (independent confirmation still OPEN)

- Reproduced on fixed integrated main `ebf56700fc911c6e59ed9756e267a952526f665f`:
  original 48 pairs, exactly 12 count-update load differences; other 36 agree.
  Raw baseline artifact `54bc03ba-9fa5-4cf9-98ec-01016d8abde3`.
- Root cause: RequestCount was a separate scalar condition with no appended
  ordinary-variable representation. Preserve the original decimal candidate,
  append positioned ordinary argument targets, and use the existing candidate
  action scheduler. Count does not become ordinary member selection.
- Repair source `ec74c6bf176423cc7eee027b3adfad8cd050644d` (initial lowering
  `bba4455751e385119bc05f117692f0e76ff2ca66`); production source unchanged at
  test revision `4812a5a4ca2304b7b752a192ff3fbc3c9d499ad8`.
- Author after: 48 original pairs / 624 transactions, including all 12 original
  count pairs, plus 252 variant pairs / 4536 transactions, zero differences.
  Raw artifact `9c74ae8f-11fe-48f6-b8e6-00513b24c27e`; permanent grouped
  regression `request_count::target_updates`, 3 tests / 1092 native-backed
  transactions plus rejection cases. Scope, limitations, bilingual report and
  exact reproduction: `verification/count-target-updates/README.md`.
- Related newly admitted capture replay defect is separately indexed by
  T2853-COUNT-UPDATE-CAPTURE-001. TX count capture (#1379) and ordinary target
  exclusions (#1364) remain separate, with author coordination recorded.
- Status remains OPEN; independent current-head review/verification and merged
  repair are required before closure. Author observations are not signoff.

### 中文摘要

在固定主线 `ebf56700fc911c6e59ed9756e267a952526f665f` 精确复现 12 项加载差异，
其余 36 对一致。根因是计数标量条件缺少普通附加目标表示；修复保留原始十进制候选，
再按位置处理普通参数目标。作者修复后原始 48 对 / 624 事务及变体 252 对 / 4536 事务均零差异，
永久共享回归覆盖 1092 个原版观测事务及错误路径。双语证据与限制见
`verification/count-target-updates/README.zh-CN.md`。独立复验和修复合入前保持 OPEN，
不替代独立批准；独立 TX 捕获和普通目标排除任务不在本修复内。
