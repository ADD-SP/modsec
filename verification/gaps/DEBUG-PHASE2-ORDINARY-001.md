# DEBUG-PHASE2-ORDINARY-001 — level-4 phase-two ordinary diagnostics

## Scope and fixture

Observed on unmodified ModSecurity v3.0.17 (local `/usr/local`, `pkg-config --modversion modsecurity` = `3.0.17`) and Rust `modsec` at `3a3486d00ccde80d42b29e52859b3c29a3849cb1`. Synthetic requests only; isolated `/tmp/t1636` fixture. The shared rule file (`rules.conf`) was:

```apache
SecRuleEngine On
SecDebugLogLevel 4
SecDebugLog /tmp/t1636/debug.log
SecRule ARGS_GET:fruit "@streq apple" "id:731201,phase:2,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:731202,phase:2,pass,nolog"
```

The three transactions, in order, were `POST /x?fruit=apple`, `GET /x?fruit=pear`, `POST /x?fruit=apple`; each proceeded through request headers and exactly one request-body/phase-two call. Both rules are ordinary `pass,nolog` rules. The first and third transactions match both rules; the second misses both. They exercise fruit match/miss, method match/miss, rule order, repeated and fresh transactions. No external requests or source modifications.

## Raw ordinary results (excluding timestamps and unrelated transaction metadata)

Unmodified C++ client used installed public headers/library and `RulesSet::loadFromUri`, `Transaction::processURI`, `processRequestHeaders`, `processRequestBody`:

```sh
pkg-config --modversion modsecurity
# 3.0.17
g++ -std=c++17 /tmp/t1636/ref.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1636/ref
/tmp/t1636/ref
# tx1 phase2=1
# tx2 phase2=1
# tx3 phase2=1
```

Debug file had 31 lines. Its phase-two ordinary evaluation sequence was:

```
tx1: rule 731201 StrEq apple against ARGS_GET:fruit -> 1; rule 731202 StrEq POST against REQUEST_METHOD -> 1
tx2: rule 731201 StrEq apple against ARGS_GET:fruit -> 0; rule 731202 StrEq POST against REQUEST_METHOD -> 0
tx3: rule 731201 StrEq apple against ARGS_GET:fruit -> 1; rule 731202 StrEq POST against REQUEST_METHOD -> 1
```

Each phase-two record was associated with the respective transaction URI and had `[4]`; sequence/order matched the file. This observation is limited to the ordinary evaluation events in this fixture; no per-rule universal formatting claim is made.

Rust permanent regression: `cargo test -p modsec --test debug_log_level --locked` at the exact revision above; 9 tests passed. In `level_four_records_phase_two_ordinary_evaluation_only`, phase two records for the same rules and inputs are, in order: `731201:true, 731202:true, 731201:false, 731202:false, 731201:true, 731202:true`. Three distinct transaction IDs are asserted; phase-one calls precede phase two, and diagnostics are emitted only for evaluated rules. Existing phase-one coverage remains in this test target. Rust's phase-two records also retain the selected label in the transaction, phase, and rule fields without exposing input strings. Existing tests retain level-zero silence, accepted level configuration, observer/message behavior, and typed filesystem errors. The pass-only `nolog` fixture does not exercise host warning delivery; the separately cited message test establishes only existing `tx.messages()` visibility. Native `HOST` warning callbacks and retained labels were observed in the separate label-control fixture, not inferred from diagnostics.

### Raw ordinary phase output

The ordinary C++ public-client stdout (all transactions; no private fields):

```text
VERSION ModSecurity v3.0.17 (Linux)
LOAD 2
URI tx=1 result=1
CALL tx=1 phase=1 result=1
CALL tx=1 phase=2 result=1 retained=0
URI tx=2 result=1
CALL tx=2 phase=1 result=1
CALL tx=2 phase=2 result=1 retained=0
URI tx=3 result=1
CALL tx=3 phase=1 result=1
CALL tx=3 phase=2 result=1 retained=0
```

Rust public-client output for the identical rules and transaction sequence:

```text
LOAD accepted
CALL tx=1 phase=1 result=Ok(Continue)
CALL tx=1 phase=2 result=Ok(Continue) retained=0
CALL tx=2 phase=1 result=Ok(Continue)
CALL tx=2 phase=2 result=Ok(Continue) retained=0
CALL tx=3 phase=1 result=Ok(Continue)
CALL tx=3 phase=2 result=Ok(Continue) retained=0
```

## Reproduction and bounds

The C++ client and generated Cargo integration test used the identical rule text, rule IDs, synthetic transaction sequence, and level-4 setting; the diagnostic destination was freshly prepared as a private temp file for each run. C++ environment: `pkg-config --modversion modsecurity`, `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`. Rust: `cargo test -p modsec --test debug_log_level --locked`. Filesystem destination was local and isolated. The C++ reference source was a temporary harness using public API only, not a source patch. This is a focused positive/miss/repeat/fresh-transaction comparison, not broad compatibility proof. No private unrelated fields are retained.
