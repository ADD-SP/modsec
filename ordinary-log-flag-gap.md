# Ordinary `log` / `nolog` operands

## 差距记录（第一阶段） / Gap record (Phase 1)

**ID:** LOAD-ORDINARY-LOG-FLAG-OPERAND-001  
**类别 / Category:** 加载语义差异 / load semantic difference  
**状态 / Status:** 修复待独立对照 / fix pending independent comparison  
**发现版本 / Found on:** `f43926d137cc85782bb01aafac6f14892c96fc0b`  
**范围 / Scope:** `SecRule`, `SecAction`, `SecDefaultAction`, `SecRuleUpdateActionById` action operands.

The reported public review case `log:feijoa` is rejected by native v3.0.17 but was accepted by the Rust loader. Ordinary `log` and `nolog` are parameterless flags. The action-list grammar now preserves an empty suffix such as `log:` for semantic validation, and loading rejects any provided operand with a typed `LoadError` message. `msg` and `logdata` remain value-taking actions.

Reported original input (preserve exact spelling):

```apache
SecRuleEngine On
SecRule REQUEST_METHOD @streq GET "id:978101,phase:1,pass,log:feijoa"
```

Permanent regression: `crates/modsec/tests/log_flag_arguments.rs`. Tests cover rule, unconditional action, default action and action update rejection, ordinary bare-flag neighbors, message/logdata, and execution results. Author-side Rust observations: run `cargo test -p modsec --test log_flag_arguments --locked`. Native paired raw observations, shared fixture files, and independent confirmation remain pending; no compatibility closure is claimed.
