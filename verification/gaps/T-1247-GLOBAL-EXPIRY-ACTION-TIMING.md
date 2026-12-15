# T-1247 — GLOBAL expiry action-list timing

- Category: semantic difference candidate; open, not confirmed.
- Affected revision: `ae9e28ac6c2909358b5487ca6762d363816db3eb`.
- Scope: prebound ordinary GLOBAL fruit label; same-action literal `setvar` and
  literal two-second `expirevar`, no-expiry baseline, plus separate-action
  control. No compatibility conclusion or claim beyond observations below.
- Origin: public merged PR #665, comment 7750990750 (T-1238 paired run).

## Existing reported observation

The report says identical three-rule synthetic fixtures were accepted by
ModSecurity 3.0.17 and Rust. A single seed action performed
`setvar:GLOBAL.positive=apple`, `expirevar:GLOBAL.positive=2`, and
`setvar:GLOBAL.baseline=apple`; independent reads saw both immediately.
After natural 2500ms, native still read both while Rust read only baseline.
Those outputs/source were preserved in public comment artifacts
`13d2adec-cde7-44c8-bcf2-840b3389cfc4`,
`c3fa976f-694d-4f08-8b0d-1d475dc23341`, and
`de209b6f-7180-4a2d-9b75-471dddc7c783`. Earlier native evidence for separate
action rules reported expiry. Therefore this is an action-layout candidate,
not evidence establishing clock rounding, expiry strictness, or timing root
cause. Follow-up T-1238 comment 7750716254 describes a failed Rust setup and is
not an additional paired result.

## Status and limitations

Open pending reproduction of the paired action layout with the same physical
rules and consistent reads, including elapsed/start-fraction variation and a
separate-action contrast. The task checkout has not yet run that reproduction;
no implementation change is justified by the reported observation alone.
Preserve exact source, environment and raw outcomes before assigning a cause.
An independent integrated replay is still required after any correction.

## 中文摘要

此项为尚未确认的 GLOBAL 到期动作时序差异候选，受影响 SHA 为
`ae9e28ac6c2909358b5487ca6762d363816db3eb`。公开评论 7750990750 报告：同一
动作列表中普通字面量赋值及两秒过期动作立即均可读取；自然等待 2500 毫秒后，
原生仍读到正向标签，而 Rust 只读到无过期基线。该报告及先前分离动作布局结果
不足以判定时钟舍入或严格过期边界。当前为开放状态；需先在相同规则和查询下
复现并保留来源、环境及原始结果。不得据此推测性修改实现。
