# TX-ASSIGNMENT-EXTRA-EQUALS-001 — literal RHS delimiter

## Scope / 原始问题与范围

The report for public issue #826 (#7760504252) identifies a SecLang load mismatch for an ordinary TX label assignment: `setvar:TX.label=lychee=rambutan`. The minimum reproducer is `SecRuleEngine On` followed by `SecAction "id:900001,phase:1,pass,log,setvar:TX.label=lychee=rambutan"`. The scope is parser admission only, not runtime state, policy, or action effects. / 公开问题 #826（#7760504252）报告普通 TX 标签赋值 `setvar:TX.label=lychee=rambutan` 的 SecLang 加载不一致。最小复现为 `SecRuleEngine On` 以及 `SecAction "id:900001,phase:1,pass,log,setvar:TX.label=lychee=rambutan"`。范围仅限解析器准入，不涉及运行时状态、策略或动作效果。

## Official observation / 官方观测

Unmodified local ModSecurity v3.0.17 public C++ API (`RulesSet::loadFromUri`) was tested on byte-identical physical fixtures using a native public-API probe. The ordinary extra-equals form returned `-1` (`Expecting an action, got: =rambutan`); colon and whole-argument-quoted single-equals `setvar:'TX.label=lychee'` returned `1`. Both quoted and unquoted extra-equals forms returned `-1`. A previous report misattributed `Expecting an action, got: =lychee\'\"` to the whole-argument-quoted control; remeasurement attributes that diagnostic to the different input `setvar:TX.label='TX.label=lychee'`. The old raw row therefore does not establish rejection of the quoted-simple control. Native reconciliation artifact `61724068-1625-430e-bad0-b1955f737617` (SHA-256 `0fe80124b42d4471b8d24df95c02cd96005e47634372da0216f6299f070d85f5`) contains 60 physical fixtures, hashes, raw outcomes, executable probe, commands, environment and bilingual scope/limits. Reproduce in its README: `c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native; python3 run.py`; `pkg-config --modversion modsecurity` reports 3.0.17. No instrumentation. / 未修改的 ModSecurity v3.0.17 公共 C++ API（`RulesSet::loadFromUri`）通过原生公共 API 探针测试逐字节相同的物理夹具。普通额外等号形式返回 `-1`（`Expecting an action, got: =rambutan`）；冒号控制及整项加引号的单等号形式 `setvar:'TX.label=lychee'` 返回 `1`。带引号和不带引号的额外等号形式均返回 `-1`。早期报告把 `Expecting an action, got: =lychee\'\"` 错误归因于整项加引号控制；重测确认该诊断来自不同输入 `setvar:TX.label='TX.label=lychee'`。旧原始行并不能证明简单带引号控制遭拒。原生复核材料 `61724068-1625-430e-bad0-b1955f737617`（SHA-256 `0fe80124b42d4471b8d24df95c02cd96005e47634372da0216f6299f070d85f5`）含 60 个物理夹具、哈希、原始结果、可执行探针、命令、环境和中英范围/局限。复现见其 README：`c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native; python3 run.py`；`pkg-config --modversion modsecurity` 为 3.0.17。未使用插桩。

## Rust regression / Rust 回归

The permanent load regressions require typed physical load failure for the extra unquoted `=` and acceptance of colon and whole-argument-quoted single-equals controls, matching the measured native outcomes. The generated statement parser/source mapping remains in use; admission is scoped to ordinary TX literal assignment values, preserving macro and apostrophe handling. Command: `cargo test -p modsec --test setvar_assignment_equals --locked`. / 永久加载回归要求额外未加引号的 `=` 返回带物理位置的加载错误，并接受冒号及整项加引号的单等号控制，与原生实测一致。继续使用生成式语句解析器和源映射；准入修复仅针对普通 TX 字面量赋值，保留宏及撇号处理。命令：`cargo test -p modsec --test setvar_assignment_equals --locked`。

## Limits / 局限

Evidence is for the stated ordinary TX literal, colon, and whole-assignment quoted single-equals controls only. It does not establish semantics for macros, arbitrary byte values, other variable families, runtime behavior, or every quoting form. The whole-assignment quoted single-equals control measured here is accepted by the native implementation; the same wrapper with an extra equals is rejected. / 证据仅覆盖所述普通 TX 字面量以及冒号/单等号控制；不推断宏、任意字节值、其他变量族、运行时行为或所有引号写法的语义。特别是，上述官方实现实测拒绝所测试的带引号形式。

## Literal physical-fixture reconciliation (2026-12-16)

To remove ambiguity about SecAction's outer quoting, five distinct complete files are preserved in `TX-ASSIGNMENT-EXTRA-EQUALS-001/`; `SHA256SUMS` records their exact byte digests. Each file is independently passed by path to the unmodified public native probe (no edits or instrumentation). Native results:

| file | result |
|---|---|
| `ordinary-extra-equals.conf` (`setvar:TX.label=lychee=rambutan`) | `-1`, `Expecting an action, got: =rambutan` |
| `quoted-action-colon.conf` (`setvar:TX.label=lychee:rambutan`) | `1` |
| `whole-quoted-simple.conf` (`setvar:'TX.label=lychee'`) | `1` |
| `argument-value-quoted.conf` (`setvar:TX.label='TX.label=lychee'`) | `-1`, `Expecting an action, got: =lychee'` |
| `whole-quoted-extra.conf` (`setvar:'TX.label=lychee=rambutan'`) | `-1`, `Expecting an action, got: =rambutan'` |

Command: `c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native`; then `/tmp/native "$PWD/<fixture>.conf"` for each file. `pkg-config --modversion modsecurity` = `3.0.17`. These results supersede any statement that whole-argument-quoted simple assignment is rejected. The earlier historical raw generator cannot be reconstructed from the presently available repository files; its ambiguous `fixture value=...` row is not evidence for the physical source line. The independent #839 public result agrees on acceptance of the whole-quoted control.

Rust public consumer: `crates/modsec/tests/setvar_assignment_equals.rs::public_rust_consumer_loads_the_same_physical_fixtures_as_native_probe` reads each exact file and submits unchanged text via `Engine.load`. In table order Rust results are reject, accept, accept, accept, reject; four agree with native. The quoted-RHS `argument-value-quoted.conf` is an adjacent existing native/Rust divergence (native rejects, Rust accepts), explicitly outside the ordinary literal and controls addressed here; it remains a tracked limitation, not a claim of compatibility. Command: `cargo test -p modsec --test setvar_assignment_equals --locked`. This case plus the three other tests run in the target. / Rust 公共 API 对照：`crates/modsec/tests/setvar_assignment_equals.rs::public_rust_consumer_loads_the_same_physical_fixtures_as_native_probe` 从磁盘读取每个原始文件，并将未改动文本传给 `Engine.load`。按表格顺序，Rust 结果为拒绝、接受、接受、接受、拒绝，其中四项与原生实现一致。`argument-value-quoted.conf` 的 RHS 引号写法是相邻的既有 Rust/原生差异（原生拒绝、Rust 接受），明确不属于本次普通字面量及控制项的修正范围；作为已知局限保留，不宣称兼容。命令：`cargo test -p modsec --test setvar_assignment_equals --locked`。该测试及同目标另外三项均运行。
