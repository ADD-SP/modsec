# T-1247 — GLOBAL expiry action-list timing

- Category: observed historical discrepancy; original result not reproduced at integrated #684 head. Broader timing/action-layout scope remains open.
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

## Exact original fixture, regression, and integrated replay

The exact three rules in #665 comment 7750990750 (original checkout
`ae9e28ac6c2909358b5487ca6762d363816db3eb`) were:

```apache
SecRule REQUEST_URI "@streq /seed" "id:812301,phase:1,pass,nolog,setvar:GLOBAL.positive=apple,expirevar:GLOBAL.positive=2,setvar:GLOBAL.baseline=apple"
SecRule GLOBAL:positive "@streq apple" "id:812303,phase:1,pass,log,msg:'positive-apple',logdata:'value=%{GLOBAL.positive}'"
SecRule GLOBAL:baseline "@streq apple" "id:812304,phase:1,pass,log,msg:'baseline-apple',logdata:'value=%{GLOBAL.baseline}'"
```

The declaration is exactly `expirevar:GLOBAL.positive=2` (two seconds).
Original sequence: `/seed`, fresh `/read` immediately, natural 2500 ms sleep,
then fresh `/read`; no clock manipulation, external traffic, or chain. The
public artifact `de209b6f-7180-4a2d-9b75-471dddc7c783` retains source linkage,
commands and environment (Linux x86_64, Debian 13, g++ 14.2.0, local
unmodified ModSecurity 3.0.17 and Rust `modsec 0.1.0`), and raw outputs. At
that old SHA native emitted labels 812303 and 812304 at all three reads; Rust
emitted both initially and at immediate read, then only 812304 after the
natural wait. These are historical reported observations, not a current
compatibility conclusion.

The permanent Rust public API regression is
`global_expiry_original_two_second_sequence_keeps_uppercase_value` in
`crates/modsec/tests/global_keyed_reader.rs`. It uses the same three rule bytes,
waits naturally for 2500 ms, and asserts the ordinary labels at seed, immediate
read, and delayed read. The existing deterministic zero-second spelling
regression remains in place. The timed test is required to exercise the exact
nonzero input; it does not assert clock/deadline internals.

Public #684 independent integrated replay is recorded in comment 7751564570
and artifact `9e9d361d-bad5-4c25-938f-88d33018ccf9`; archived exact source,
configuration, raw output and reproduction materials are artifact
`684c7133-7692-41c7-ad17-c7fd46cf7a96` (SHA-256
`308b0b45dea836d065b5363ebabe03badd613d627981188df0261b0e617b18ee`). At
integrated SHA `0b49be9cbe4ecfde063ef659a831b2320a8c8e9b`, native and Rust both
retained the uppercase positive value after the same natural wait. Both expired
a distinct positive member with lowercase `global` and retained its no-expiry
baseline. Thus the earlier Rust-side outcome was not reproduced; neither this
nor the historical results establish exact expiry boundaries, action-layout
causation, or general GLOBAL timing compatibility. Other casing/layout and
lifetime behavior remain outside closure.

Reproduction linkage: original paired run used `cargo run --locked -p modsec
--example t1238_expiry_pair`; native command was `g++ -std=c++17 -O2 -Wall
-Wextra /tmp/t1238.cpp -o /tmp/t1238 $(pkg-config --cflags --libs
modsecurity) -pthread && /tmp/t1238`. Integrated replay commands and raw
records are in the cited evidence artifacts; do not infer artifact contents
beyond the cited public records.

## 中文摘要

历史差异报告来自原始 SHA `ae9e28ac6c2909358b5487ca6762d363816db3eb`，公开
#665 评论 7750990750。该报告称：三条规则中同一普通字面量动作先赋值，再执行精确
两秒声明 `expirevar:GLOBAL.positive=2`，并写入无过期基线；`/seed` 和立即新事务
`/read` 均读取正向值及基线，自然等待 2500 毫秒后原生仍读到两者，而 Rust 仅读到
基线。这是历史报告，不代表当前已复现行为；先前分离动作布局的报告也不能证明时序或
动作布局是根因。

公开 #684 评论 7751564570 记录了集成 SHA
`0b49be9cbe4ecfde063ef659a831b2320a8c8e9b` 上的独立复验：Rust 与未修改 ModSecurity
3.0.17 在相同自然等待序列后都保留大写 GLOBAL 正向值；小写 `global` 对照均过期，
无过期基线均保留。因此原历史 Rust 结果未在该集成版本重现。#665 原始报告所引用的
原始结果/命令/环境，以及 #684 的复验材料仅按公开评论和其中可访问的证据声明引用；
不把不可访问附件内容视作本次独立核验。具体原规则、复现程序及报告所述环境见上文。

### 原始反例及集成复验更新

原始三条规则、精确两秒声明 `expirevar:GLOBAL.positive=2` 及 `/seed`、立即
`/read`、自然等待 2500 毫秒、再次新事务 `/read` 序列，现已纳入永久回归
`global_expiry_original_two_second_sequence_keeps_uppercase_value`。回归断言普通
规则消息标签，不检查时间/期限内部状态；原确定性零秒大小写回归保留。
更广的过期边界、动作布局因果、其他大小写/布局及 GLOBAL 生命周期语义仍开放，不能
据此宣称全面兼容或关闭差距。
