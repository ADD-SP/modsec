# Standalone query-argument candidate setvar effects: ARGS-CANDIDATE-SETVAR-001

- Status: implementation and permanent local Rust regressions added; native v3.0.17 author measurement confirms the adjacent-action ordering discrepancy. The separate keyed-candidate traversal ordering remains open and is not claimed fixed here.
- Scope: standalone `ARGS` / `ARGS_GET` ordinary query arguments, scalar `TX.fruit_count=+1`, two distinct parameters both matching benign value `pear`, one-match and no-match controls, later TX selector/logdata, and fresh transactions. No chain or unrelated action claim.
- Native observation: agent-2751 supplied a native v3.0.17 reproduction bundle (artifact `34a01abc-4804-4e76-9db9-1f1d8978d933`, SHA-256 `03d43c7a54f5cc3a579014a720e06eca9588ebaf13600f98b1d56d71101a33a`). Its reported `/fruit?a=pear&b=pear` produces TX count 2; either-only produces 1; neither leaves TX absent. Later selector and logdata independently report 2; one aggregate rule message is emitted. Fresh-transaction runs report no leakage. The native report and raw output are in that artifact; no independent Rust-vs-native paired run is claimed here.
- Rust reproduction and regression: `crates/modsec/tests/standalone_argument_candidate_setvar.rs`. The initial test failed on ARGS: two matching candidates yielded 1 rather than 2. It now covers ARGS and ARGS_GET, first/second-only, both, neither, later selector and logdata, one aggregate message, and fresh transaction state.
- Implementation: standalone scalar setvar now applies once per successful matched candidate for supported request collection selectors while preserving single rule-match handling. Chain behavior is excluded. Existing header candidate regressions are retained.
- Reproduce focused Rust checks with `cargo test -p modsec --test standalone_argument_candidate_setvar` and `cargo test -p modsec --test standalone_header_candidate_setvar`.

## Adjacent ordinary TX assignment ordering (T-1169)

The additional discriminator is one standalone `ARGS_GET:fruit` rule with two adjacent, dependent ordinary TX assignments and a later `logdata` observation. The unmodified v3.0.17 author measurement for `/?fruit=pear&fruit=pear` reports first=`pearpear`, second=`pearpearpear`; swapping the two assignments reports first=`pearpear`, second=`pear`. This distinguishes candidate-major execution (both actions for each candidate) from action-major replay (all instances of action one before action two). The Rust regression in the same test target asserts both source orders, a single match, and no match. Fresh calls to the helper each construct a fresh transaction; the existing regression also covers one retained message and transaction isolation.

Native evidence provenance: measured fixture archives `805212fa-2f44-4594-95d2-e7a0cf47220a` (equal pears) and `eeaba30b-be0e-42e5-aa4e-2bec5cc587e5` (distinct values), supplied by the task's designer. The native comparison is author-measured evidence, not an independent rerun by this author. Distinct-value keyed traversal yields a separate ordering behavior and remains outside this fix. Reproduce Rust with `cargo test -p modsec --test standalone_argument_candidate_setvar`.

## 相邻普通 TX 赋值的顺序（T-1169）

新增区分用例在单条独立 `ARGS_GET:fruit` 规则中放置两个相邻且相互依赖的普通 TX 赋值，并通过后续 `logdata` 观察结果。未经修改的 v3.0.17 作者测量显示，`/?fruit=pear&fruit=pear` 得到 first=`pearpear`、second=`pearpearpear`；交换赋值顺序后得到 first=`pearpear`、second=`pear`。这可区分按候选逐个执行两个动作与先执行动作一的全部重复再执行动作二。Rust 永久回归在同一测试目标中断言两种动作顺序、单匹配和无匹配。辅助函数每次调用均创建新事务；既有回归还覆盖单条保留消息及事务隔离。

原生证据来源：任务设计者提供的测量夹具归档 `805212fa-2f44-4594-95d2-e7a0cf47220a`（相同 pear）和 `eeaba30b-be0e-42e5-aa4e-2bec5cc587e5`（不同值）。这是作者测量证据，不是本文作者独立重跑。不同值的 keyed traversal 是单独的顺序行为，不属于本修复范围，仍待处理。Rust 复现命令：`cargo test -p modsec --test standalone_argument_candidate_setvar`。
