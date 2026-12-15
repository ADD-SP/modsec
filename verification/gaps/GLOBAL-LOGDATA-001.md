# GLOBAL macro expansion in retained logdata (GLOBAL-LOGDATA-001)

- Category: semantic difference.
- Status: implemented; independent fixed-main recheck pending. Do not close until independent recheck of the merged/main version confirms the original counterexample.
- Scope: ordinary scalar `GLOBAL.name` macro reads in logged `logdata`, using the transaction's already-selected GLOBAL key (or the existing empty/default key when none was selected). No other namespaces, user data, persistence backend, or macro contexts are changed.
- Found on: `d6b52f7955b49861d78b168c9566829d35b221ec`; source evidence is public PR #449 comment 7733074475, which reports the same baseline checkout and v3.0.17 reference.

## Original counterexample and controls

```apache
SecRuleEngine On
SecRule REQUEST_URI "@streq /seed" "id:78411,phase:1,pass,nolog,setvar:GLOBAL.label=apple"
SecRule REQUEST_URI "@streq /seed" "id:78412,phase:1,pass,log,msg:'macro-readback',logdata:'label=%{GLOBAL.label}'"
SecRule REQUEST_URI "@streq /control" "id:78413,phase:1,pass,log,msg:'static-control',logdata:'label=STATIC-MARKER'"
```

The baseline native public API on unmodified libmodsecurity v3.0.17 produced `label=apple` for `/seed` and `label=STATIC-MARKER` for `/control`. Baseline Rust returned `State(InvalidMacro("GLOBAL.label"))` for `/seed`; `/control` returned `Continue` and the literal logdata. These observations, commands, versions, and native/Rust output artifacts are recorded in PR #449 comment 7733074475. Native command: `c++ -std=c++17 /tmp/t836/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t836/native && /tmp/t836/native`; Rust command: `cargo run --locked -p modsec --example t836_logdata`. At the time, these were synthetic local requests only.

## Cause and fix

The retained logdata projection used the general message expander, which deliberately had no GLOBAL binding. Route both the initial retained-logdata projection and the post-action re-projection through a dedicated expander supplied the transaction's existing `GlobalBinding` and selected collection key. This resolves only `GLOBAL.*` through `GlobalBinding::get_for`, copies the bytes into the output, and keeps existing typed errors for malformed references/storage failures. Missing values expand empty, and ordinary message/tag/operator contexts are unchanged. Same-rule assignments remain visible in the existing post-action projection.

## Permanent regression and current evidence

Public API tests are in `crates/modsec/tests/rule_messages.rs`:

- `logdata_global_readback_after_ordinary_assignment_and_static_control` preserves the exact four-rule counterexample/control above.
- `logdata_reads_current_keyed_global_value_after_same_rule_assignment` covers same-rule set then logged read, a subsequent transaction on the same ruleset, same-key overwrite, and no accidental value under a different key.
- The same public-API test asserts missing-value expansion is empty before assignment and that reading the selected `berry` key does not leak the value stored under `fruit`.
- Existing TX logdata regressions remain in the same integration suite.

Commands run:

- `cargo test -p modsec --test rule_messages --locked -q` — passed, 61 tests.
- `RUSTFLAGS='-D warnings' cargo test --workspace --locked` — passed (all workspace tests and doctests).
- `RUSTFLAGS='-D warnings' cargo build --workspace --locked` — passed.
- `RUSTFLAGS='-D warnings' cargo clippy --workspace --all-targets --locked -- -D warnings` — passed.
- `cargo +nightly fmt --all -- --check` — passed.
- `git diff --check` — passed.

No independent post-fix native or fixed-main replay is claimed here. Preserve this finding open until independent main recheck as required by §5.5.

## 中文

- 类别：语义差异。
- 状态：已实现；等待独立主线复验。独立复验合并后的主线并确认原反例之前，不得关闭。
- 范围：日志 `logdata` 中普通标量 `GLOBAL.name` 宏读取，使用事务当前选定的 GLOBAL 键；未选键时沿用现有空/默认键。未修改其他命名空间、用户数据、持久化后端或其他宏上下文。
- 发现版本：`d6b52f7955b49861d78b168c9566829d35b221ec`；原始证据为公开 PR #449 评论 7733074475，其中记录了基线及 v3.0.17 参照结果。

上述原始规则在未修改的 libmodsecurity v3.0.17 公共 API 中，`/seed` 的日志数据为 `label=apple`，`/control` 为 `label=STATIC-MARKER`。基线 Rust 的 `/seed` 返回 `State(InvalidMacro("GLOBAL.label"))`，静态控制成功。详细命令、版本及原始输出见 PR #449 评论 7733074475。

根因是保留日志数据时使用不含 GLOBAL 绑定的通用消息展开器。修复后，两处日志数据展开均使用现有 `GlobalBinding` 和事务当前选定键，通过 `GlobalBinding::get_for` 读取；缺失值展开为空，格式错误及存储错误仍以强类型错误返回。其他消息、标签及操作符上下文不变。永久公共 API 回归位于 `crates/modsec/tests/rule_messages.rs`。当前独立主线复验仍待完成，故本差距保持开放。
