# RULE-REMOVE-BY-MSG-QUOTED-001 — quoted multi-word startup selector

- Category: confirmed compatibility gap / parser acceptance
- Status: integrated implementation and permanent regression present; closure pending evidence reconciliation
- Discovered on: `6a8b38e94e0998d1b42d9876b65c76e3ad21b88a`
- Original public evidence: modsec issue #475 comment 7734010658 (T865)
- Fix: PR #498, commit `a8c53021…`; integrated revision
  `3536983d00cbc87af2c79cb3da09d887232ff345`
- Independent integrated report: T911, public issue #498 comment 7734976261,
  reported at `3536983d00cbc87af2c79cb3da09d887232ff345`. Treat this as the
  provenance link for the recheck, not as a substitute for recording the
  individual observations and reproduction environment below.

## Minimal reproducer

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:7101,phase:1,pass,msg:'keep pear label'"
SecRule REQUEST_METHOD "@streq GET" "id:7102,phase:1,pass,msg:'remove pear label'"
SecRuleRemoveByMsg "remove pear label"
```

At the original discovery SHA, local unmodified v3.0.17 public API accepted
this input (`load=2`); a fresh GET reported rule IDs 7101 then 7102 and a fresh
POST reported no matches. Rust rejected line 4 with `invalid rule metadata
selector`, so no Rust transaction result existed. This establishes the
specific parser-acceptance gap, not a paired retained-ID comparison.

Original native reproduction (using its supplied recorded client source):

```sh
g++ -std=c++17 verification/reference-regression/ordinary-labels/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/labels
/tmp/labels
cargo test --locked -p modsec --test target_update startup_remove_by_msg
```

The original public observation's fixture, environment/artifact links and raw
output are in comment 7734010658. Preserve that provenance; no broader input
matrix is claimed here.

## Permanent regressions and current self-test

`crates/modsec/tests/target_update.rs` contains the original quoted selector
and a no-removal control. Both share one immutable compiled ruleset across
fresh GET, POST, GET transactions. The expected ordered IDs are positive
control `[7101,7102]`, `[]`, `[7101,7102]`; selected `[7101]`, `[]`, `[7101]`.
Thus the checked-in regression exercises retained ID 7101, removal of 7102,
a no-match POST and fresh GET. The paired selector/error-control test also
checks missing, empty, unterminated and trailing-token selectors plus accepted
legacy unquoted one-word syntax.

Command run at this checkout:

```sh
cargo test --locked -p modsec --test target_update startup_remove_by_msg -- --nocapture
```

Result: **2 passed, 0 failed**. This is implementation self-test, not
independent native evidence.

## Independent recheck and scope boundary

Public integrated report #498 comment 7734976261 (T911) is linked above. The
current record does not transcribe its individual outputs, environment or
replay command; therefore it cannot yet assert from this record alone that all
§5.5 closure conditions have been evidenced. Reconcile that report and retain
its exact command/environment and actual results before closing. In
particular, distinguish the original #475 acceptance observation from a
paired comparison of ordered retained IDs, the no-removal control, miss and
fresh GET. Do not infer related malformed, escaping, case, regex, nonliteral,
or custom-pattern shapes absent explicit evidence.

## Scope / 范围

Observed scope is ordinary quoted literal multi-word `msg` metadata matching
the public counterexample. No regex, nonliteral, custom-pattern, escaping, or
broader parser compatibility is implied. The related whitespace/case and
malformed native matrix is outside the demonstrated scope here.

已观察范围仅为公开反例中的普通引号多词 `msg` 元数据字面值。不表示支持正则、
非字面值、自定义模式、转义或更广泛的解析器兼容性。相关空白、大小写及错误输入
的原生矩阵不属于此处已证明范围。
