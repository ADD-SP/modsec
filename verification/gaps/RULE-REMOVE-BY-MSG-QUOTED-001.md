# RULE-REMOVE-BY-MSG-QUOTED-001 — quoted multi-word startup selector

- Category: confirmed compatibility gap / parser acceptance
- Status: Rust regression added; independent integrated verification pending
- Discovered on: `6a8b38e94e0998d1b42d9876b65c76e3ad21b88a`
- Fix under test: `4673f74705d8c98f6327261969582de1eae65e66`
- Public evidence: modsec issue #475 comment 7734010658 (T865)

## Minimal reproducer

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:7101,phase:1,pass,msg:'keep pear label'"
SecRule REQUEST_METHOD "@streq GET" "id:7102,phase:1,pass,msg:'remove pear label'"
SecRuleRemoveByMsg "remove pear label"
```

The unmodified local v3.0.17 public API accepted this input (`load=2`). A fresh
GET ran both rules in order and reported IDs 7101 and 7102; a fresh POST
reported no matching IDs. Rust at the discovery revision rejected line 4 with
`invalid rule metadata selector`, so no Rust transaction result existed.
This is specifically an acceptance gap, not evidence of a paired retained-ID
comparison. The public observation records its fixture, client artifacts and
raw output in comment 7734010658. Reproduce its native command with the
recorded client source:

```sh
g++ -std=c++17 verification/reference-regression/ordinary-labels/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/labels
/tmp/labels
cargo test --locked -p modsec --test target_update startup_remove_by_msg
```

## Permanent Rust controls and current result

`crates/modsec/tests/target_update.rs` preserves the exact rule/directive
fixture and adds a positive fixture without the removal directive. Each is
run as GET, POST, GET on separate transactions sharing one compiled ruleset.
Observer IDs are the evaluated retained rules: positive fixture
`7101,7102,7101,7102,7101,7102`; selector fixture `7101,7101,7101`.
Thus selection removes only the exact multi-word message, does not leak state
between transactions, and leaves the nonmatching POST without changing the
ruleset. Error controls cover missing, empty, unterminated, trailing-token
selectors; unquoted one-word legacy form remains accepted.

Reproduce on this fix:

```sh
cargo test --locked -p modsec --test target_update startup_remove_by_msg -- --nocapture
```

## Scope / 范围

Observed scope is ordinary quoted literal multi-word `msg` metadata, matching
the exact public counterexample. The tests do not imply regex, nonliteral,
custom-pattern, escaping, or broader parser compatibility. Native matrix
comparisons for related whitespace/case and malformed controls are tracked
with the participating Designer evidence; independent review is still
required.

已观察范围仅为公开反例中的普通双引号多词 `msg` 元数据字面值。测试不
表示支持正则、非字面值、自定义模式、转义或更广泛的解析器兼容性。空格、
大小写及错误输入的原生对照由 Designer 另行记录；仍须独立复核。
