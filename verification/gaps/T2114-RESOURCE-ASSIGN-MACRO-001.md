# T2114-RESOURCE-ASSIGN-MACRO-001 — RESOURCE setvar RHS expansion

- Category: semantic difference.
- Status: implementation added; paired AFTER evidence pending.
- Discovery: public report #7793168163 on PR #1012; the native v3.0.17 run shows `RESOURCE.juice=%{RESOURCE:pulp}` (and the dot alias) copying an existing bound scalar, while Rust returned `InvalidMacro("RESOURCE:pulp")` followed by `PreviousExecutionFailed`.
- Scope: ordinary `setvar:RESOURCE.<literal-member>=<operand>` with a preexisting bound literal scalar; colon and dot macro spellings, case-insensitive source lookup, byte-preserving copied value. Literal/TX behavior and arithmetic path remain separate.
- Root cause: the assignment path expanded its RHS using a generic macro context without the currently selected RESOURCE key. The retained-logdata expander already had the RESOURCE-aware lookup, but the setvar path did not use it.
- Fix: setvar RHS expansion now passes the selected collection context through that RESOURCE-aware expansion path. Added permanent integration coverage for both selector aliases, case, and subsequent scalar reads.
- Verification evidence: source-built BEFORE/AFTER public native comparison is being collected for this fix checkpoint. Original public counterexample and raw facts are linked in PR #1012 comment #7793168163. Implementation checkpoint is recorded in task T-2119.
- Limits: no support claim for dynamic selectors, absent values, pending bindings, deletion, or changes to arithmetic and other macro contexts. No FFI/unsafe/dependency changes.
