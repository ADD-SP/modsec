# GLOBAL-COLON-LOGDATA-001

- Category: semantic difference. Status: open; not fixed by T-3424.
- Observed Rust SHA: `cb6a6c9027bbc105c837f8897a5e5c3af75da380`.
- Scope: colon-separated GLOBAL member macros in retained logdata. Distinct
  from the dot spelling covered by `GLOBAL-LOGDATA-001.md` and from destructive
  expiry capture in `OWN-RULE-EXPIRY-LOGDATA-001.md`.
- Input: `verification/own-rule-expiry/global-colon-out-of-scope.conf`, fresh
  synthetic GET, remote `127.0.0.1`. No external traffic or instrumentation.
- Native unmodified v3.0.17 accepts four rules and completes phase 1. Rule 9642
  logdata is `pear|pear|plum|GET`; rule 9643 logdata is `later=`.
- Rust accepts loading but returns
  `State(InvalidMacro("global:label"))` during phase 1.
- Raw actuals: `verification/own-rule-expiry/native-global-colon-out-of-scope.out`
  and `rust-global-colon-out-of-scope.out`. Programs, environment and exact build
  commands: `verification/own-rule-expiry/README.md`; run each probe with the
  input above. Dot-only GLOBAL fixtures in that directory complete successfully.
- Root cause remains to be independently confirmed. No assertion of equivalence
  for other macro contexts, malformed selectors, chains or multiMatch. The
  existing input and actuals are permanent counterexample evidence; a future
  fix must add a passing public-API regression and obtain independent recheck.

## 中文

- 类别：语义差异；状态：未解决，T-3424 未修复此项。
- Rust 观测版本、完整输入、双方原始输出及重跑命令见上述路径。
- 原版 v3.0.17 接受并执行，规则 9642 的日志数据为
  `pear|pear|plum|GET`，规则 9643 为 `later=`；Rust 加载成功，但第一阶段
  返回 `State(InvalidMacro("global:label"))`。
- 范围仅为保留日志数据中冒号分隔的 GLOBAL 成员宏，与点分隔及过期捕获
  问题分别记录。其他宏上下文、畸形选择器、链与 multiMatch 未作等价声明。
  根因尚待独立确认；后续修复须添加公开 API 回归并独立复验。
