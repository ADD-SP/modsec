# T-1145 — Keyed scalar DURATION in retained rule text

Status: implemented; awaiting independent review and exact-head recheck. Related open case: [T-1123 retained-text expansion](/verification/gaps/T-1123-duration-retained-text.md) and PR #622 review comment [#6358837331](https://github.com/ADD-SP/modsec/pull/622#pullrequestreview-6358837331), which recorded the keyed-message discrepancy. This record is specifically the load-time admission slice; it does not change runtime text expansion.

## Original and reduced counterexample

Original ordinary phase-one rule (synthetic `apple` label):

```apache
SecRule REQUEST_METHOD "@streq GET" "id:9981,phase:1,pass,msg:'fruit %{DURATION.apple}'"
```

Reduced input, with field varied between `msg` and `logdata`, and key separator varied between dot and colon:

```apache
SecRule REQUEST_METHOD "@streq GET" "id:9981,phase:1,pass,msg:'%{DURATION.apple}'"
SecRule REQUEST_METHOD "@streq GET" "id:9981,phase:1,pass,msg:'%{DURATION:apple}'"
```

Controls include unkeyed `%{DURATION}`, mixed-case `%{duration}`, ordinary literal text, and ordinary literal `TX:fruit` text. Tests are in `crates/modsec/tests/duration_text_admission.rs`.

## Native v3.0.17 public API observation

Environment: local `/usr/local` ModSecurity, `pkg-config --modversion modsecurity` => `3.0.17`. A small C++ caller constructs a fresh `modsecurity::RulesSet` and calls public `RulesSet::load()` on each synthetic rule. Source is preserved at `verification/gaps/T-1145-native-matrix.cpp`; reproduce with:

```sh
g++ -std=c++17 verification/gaps/T-1145-native-matrix.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1145-native && /tmp/t1145-native
```

Observed acceptance matrix (return `1` accepted, `-1` rejected):

| Field | Text | Native |
|---|---|---|
| msg | `fruit %{DURATION}` | accept (1) |
| msg | `%{DURATION.apple}` | reject (-1) |
| msg | `%{DURATION:apple}` | reject (-1) |
| msg | `literal TX:fruit` | accept (1) |
| logdata | `fruit %{DURATION}` | accept (1) |
| logdata | `%{DURATION.apple}` | reject (-1) |
| logdata | `%{DURATION:apple}` | reject (-1) |
| logdata | `literal TX:fruit` | accept (1) |

Rust regression compares the corresponding load outcomes and asserts structured `LoadErrorKind::Syntax`, source line 2, and scalar-key diagnostic for both keyed forms. It also checks mixed-case unkeyed reference and unrelated valid metadata fields.

## Implementation and limits

Validation is at the rule-action compilation layer, for retained `msg`/`logdata` values only. A keyed reference is rejected when a `%{...}` macro's variable begins with case-insensitive `DURATION` followed by `.` or `:`. Other variables, raw literal text, and unkeyed scalar DURATION remain accepted. No runtime expansion, clock, FFI, policy, or unsafe code was changed. This is scoped evidence, not a claim of complete macro grammar parity or general v3.0.17 compatibility.
