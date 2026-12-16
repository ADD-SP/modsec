# TX-ASSIGNMENT-EXTRA-EQUALS-001 — literal RHS delimiter

## Scope / 原始问题与范围

The report for public issue #826 (#7760504252) identifies a SecLang load mismatch for an ordinary TX label assignment: `setvar:TX.label=lychee=rambutan`. The minimum reproducer is `SecRuleEngine On` followed by `SecAction "id:900001,phase:1,pass,log,setvar:TX.label=lychee=rambutan"`. The scope is parser admission only, not runtime state, policy, or action effects. / 公开问题 #826（#7760504252）报告普通 TX 标签赋值 `setvar:TX.label=lychee=rambutan` 的 SecLang 加载不一致。最小复现为 `SecRuleEngine On` 以及 `SecAction "id:900001,phase:1,pass,log,setvar:TX.label=lychee=rambutan"`。范围仅限解析器准入，不涉及运行时状态、策略或动作效果。

## Official observation / 官方观测

Unmodified local ModSecurity v3.0.17 public C++ API (`RulesSet::loadFromUri`), using `/tmp/eq.rules` as the physical source, returned `-1` and `Rules error. File: /tmp/eq.rules. Line: 2. Column: 72. Expecting an action, got:  =rambutan"`. A colon control (`lychee:rambutan`) loaded (`1`). The exact whole-assignment quoted control `setvar:'TX.label=lychee'` was also rejected: `-1|Rules error. File: /tmp/eq.rules. Line: 2. Column: 74. Expecting an action, got:  =lychee'\"`. It is not an acceptance control. The local executable was built from `#include <modsecurity/modsecurity.h>` and `<modsecurity/rules_set.h>` with `c++ -std=c++17 /tmp/eq.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/eq`; `pkg-config --modversion modsecurity` reports 3.0.17. No instrumentation was used. / 未修改的本地 ModSecurity v3.0.17 公共 C++ API（`RulesSet::loadFromUri`）以 `/tmp/eq.rules` 为物理源，返回 `-1`，错误为 `Rules error. File: /tmp/eq.rules. Line: 2. Column: 72. Expecting an action, got:  =rambutan"`。冒号控制值 `lychee:rambutan` 可加载。尝试单引号变体（`setvar:'TX.label=lychee=rambutan'`、`setvar:TX.label='lychee=rambutan'`）也被拒绝并产生解析错误；该带引号形式官方拒绝而 Rust 接受，作为单独未解决差异记录，不属于额外等号修复。未使用插桩。

## Rust regression / Rust 回归

Before the change the Rust compiler accepted the minimum fixture (the new regression failed its expected rejection). The focused test requires typed physical load failures for the second unquoted `=` and whole-assignment quoted single-equals form, while the colon control remains accepted. For the exact quoted form Rust previously loaded successfully; after correction it reports `quoted setvar expression is not an assignment`. Command: `cargo test -p modsec --test setvar_assignment_equals --locked` (3 passed). The generated statement parser and source mapping remain in use; the change is in compiler semantic admission and reports the existing physical-line `LoadError`. / 修复前 Rust 编译器接受最小夹具（新增回归因预期拒绝而失败）。定向测试现在要求第二个未加引号的 `=` 产生带物理行信息的加载错误，并接受冒号控制。整项加引号的形式官方拒绝、Rust 接受，作为单独未解决差异记录。命令：`cargo test -p modsec --test setvar_assignment_equals --locked`（3 项通过）。继续使用生成式语句解析器和源映射；改动位于编译器语义准入，并返回现有带物理行号的 `LoadError`。

## Limits / 局限

Evidence is for the stated ordinary TX literal, colon, and whole-assignment quoted single-equals controls only. It does not establish semantics for macros, arbitrary byte values, other variable families, runtime behavior, or every quoting form. The whole-assignment quoted form measured here rejects on the native implementation. / 证据仅覆盖所述普通 TX 字面量以及冒号/单等号控制；不推断宏、任意字节值、其他变量族、运行时行为或所有引号写法的语义。特别是，上述官方实现实测拒绝所测试的带引号形式。
