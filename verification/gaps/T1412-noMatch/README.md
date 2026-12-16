# T-1412 — `noMatch` evidence (Phase 1)

Scope is limited to benign `pear`/`apple` labels and the named operator. The UNIT fixture supplies three direct-operation rows (`operators/noMatch.json`); these are not an API contract. The public SecLang admission was measured separately.

## Native v3.0.17 admission

`probe.cpp` calls the installed public C++17 `ModSecurity` and `RulesSet::load(const char*)` APIs. `pkg-config --modversion modsecurity` reported `3.0.17`; headers are `/usr/local/include/modsecurity`. Run:

```sh
g++ -std=c++17 -Wall -Wextra -Werror -pedantic probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/noMatch-probe
/tmp/noMatch-probe > native-raw.txt 2>&1
```

`native-raw.txt` is the unedited outcome. For each separate small config (`SecRuleEngine On` plus one rule), canonical no-argument, mixed-case with argument, negated, ordinary argument/no-argument and the unknown-operator control all returned load result `1`. This probe measures rule admission only; it does not establish native transaction matching, retained matches, or native log labels. Unknown operator being admitted is an observed v3.0.17 limitation/control, not evidence that it means constant false.

## Rust paired behavior and boundaries

The same spelling/label forms are covered in `crates/modsec/tests/unconditional_match.rs`: direct supported SecLang forms, one and multiple candidate header values, non-negated constant false, negated positive control and ordinary pass/log message labels. Expected transaction observations: only negated rule 908 records a message (`positive fruit`); constant-false rule 907 does not. Rust rejects malformed operator syntax and unsupported syntax through its existing typed load error path. The public custom `Operator` extension trait is separately registered by name through `Engine::load_with_operators`; it is not a built-in factory for SecLang names, and no direct built-in operator factory exists. Therefore no new registration API is claimed.

The implementation is limited to SecLang `@noMatch` and `!@noMatch` within the supported target evaluator; unsupported target and collection semantics remain subject to existing evaluator behavior. This evidence does not claim broad v3 compatibility, other UNIT operations, arbitrary targets, or native transaction parity. The native probe source and raw output are preserved here; the Rust regression is preserved in the indicated integration-test file.
