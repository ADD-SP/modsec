# Ordinary `log` / `nolog` operands

## 差距记录（第一阶段） / Gap record (Phase 1)

**ID:** LOAD-ORDINARY-LOG-FLAG-OPERAND-001  
**类别 / Category:** 加载语义差异 / load semantic difference  
**状态 / Status:** 修复待独立对照 / fix pending independent comparison

## 按有效阶段选择普通规则日志 / Ordinary rule log selection by effective phase

普通 `SecRule` 的继承 `log`/`nolog` 选择遵循规则实际阶段：隐式阶段规则使用阶段 1，显式阶段规则及链规则使用其阶段。它不随配置中最近声明的其他阶段默认值变化。显式规则 `log`/`nolog` 仍优先，默认动作中的变量副作用仍执行，即使其消息未保留。

Inherited `log`/`nolog` selection for ordinary `SecRule` follows the rule's effective phase: implicit-phase rules use phase 1, while explicitly phased rules and chain rules use their phase. It does not follow the most recently declared default for another phase. Explicit rule `log`/`nolog` remains authoritative, and default-action variable effects execute even when the rule's message is not retained.

回归与有限的原版测量、范围及未决事项见 `verification/gaps/ORDINARY-LOG-PHASE-DEFAULT-001.md`。此记录仍待独立确认；不涵盖 `SecAction`、阶段准入或转换作用域。

See `verification/gaps/ORDINARY-LOG-PHASE-DEFAULT-001.md` for regressions, scoped native measurements, and limitations. Independent confirmation remains pending; `SecAction`, phase admission, and transformation scope are outside this record.
**发现版本 / Found on:** `f43926d137cc85782bb01aafac6f14892c96fc0b`  
**范围 / Scope:** `SecRule`, `SecAction`, `SecDefaultAction`, `SecRuleUpdateActionById` action operands.

The reported public review case `log:feijoa` is rejected by native v3.0.17 but was accepted by the Rust loader. Ordinary lowercase `log` and `nolog` are parameterless flags. The generated action-list parser permits an empty suffix for these names; empty suffixes are rejected as an invalid action list during parsing, while non-empty operands (including a leading space after `:`) reach semantic loading and produce a typed `LoadError` (`log/nolog takes no argument`). `msg` and `logdata` remain value-taking actions. Uppercase `LOG` is not case-folded into the ordinary lowercase action and is rejected as an unsupported action. These describe Rust behavior; native comparison remains pending.

Reported original input (preserve exact spelling):

```apache
SecRuleEngine On
SecRule REQUEST_METHOD @streq GET "id:978101,phase:1,pass,log:feijoa"
```

Permanent regression: `crates/modsec/tests/log_flag_arguments.rs`. Tests cover rule, unconditional action, default action and action update rejection; empty and whitespace-prefixed suffixes; action-name case behavior; bare flags, ordering with adjacent value-taking actions; message/logdata; and execution results. Author-side paired measurements against unchanged native v3.0.17 are retained in `verification/gaps/LOAD-ORDINARY-LOG-FLAG-OPERAND-001/evidence/designer-t1787/` (source, 156 physical fixture files and hashes, raw native and Rust-before/after observations, commands, provenance and environment). The designer observed 312 native loads (84/156 fixtures accepted and executed); Rust had 109 accepts before and 93 after over 468 loads at each endpoint. The reported `log:feijoa` case changed from accepted with rule 978101 emitted to rejected as `Syntax("log takes no argument")`. No new acceptance differences were observed. The measurements also identify pre-existing residual differences: native accepts case variants of bare flags which Rust rejects, along with space-before-colon variants; native rejects some trailing-space and empty `msg`/`logdata` forms accepted by Rust. These remain separate from this fix; this PR claims no broader compatibility or gap closure. The exact original historical public-review text was unavailable, so the stored reproduction is not claimed byte-identical to it. Designer measurements are author-side evidence, not independent confirmation.
