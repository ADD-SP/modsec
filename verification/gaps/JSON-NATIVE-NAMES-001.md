# JSON-NATIVE-NAMES-001 — nested JSON effective argument names

- **Category/status:** unresolved native naming comparison; no compatibility claim. Arrays remain outside #203's implementation scope.
- **Reported:** PR #203, review comment 6340119864; assigned follow-through 6340119864.
- **Rust behavior:** #203's public-Engine cases match nested object scalar values and use dotted path `grove.plum` for the `{\"grove\":{\"plum\":\"ripe\"}}` synthetic body. Its aggregate argument-name assertion uses the actual extracted name. This documents Rust behavior only.
- **Reference environment:** `pkg-config --modversion modsecurity` => `3.0.17`; flags from `pkg-config --cflags --libs modsecurity` => `-I/usr/local/include -lmodsecurity`. Reference source `/opt/modsecurity-3.0.17` was inspected, including `test/test-cases/regression/variable-ARGS_NAMES.json` (native POST rule targets aggregate `ARGS_NAMES`).
- **Successful public-API probe (aggregate value control only):** C++17 probe compiled with `g++ -std=c++17 $(pkg-config --cflags modsecurity) /tmp/native.cpp -o /tmp/native $(pkg-config --libs modsecurity)` and ran `/tmp/native`. Rules were `SecRuleEngine On`, `SecRequestBodyAccess On`, phase-1 `SecRule REQUEST_HEADERS:Content-Type "@contains application/json" "id:99,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON"`, and phase-2 `SecRule ARGS "@streq ripe" "id:1,phase:2,deny,status:403"`. Public `RulesSet::loadFromUri` returned 3; for body `{\"grove\":{\"plum\":\"ripe\"}}`, `processRequestBody()` returned 1 and `intervention()` returned true, status 403. This confirms native aggregate ARGS includes the nested scalar value with explicit phase-1 JSON activation. It does not reveal effective argument name/key.
- **Named-key attempts and limitation:** correction: a `RulesSet::load` result of `2` is a successful load of two rules, not a failure. The unmodified installed source `/opt/modsecurity-3.0.17/src/rules_set.cc` says `loadFromUri` returns the number of rules loaded and `-1` on failure; the public API header declares `int load(...)`. Therefore the earlier characterization of the five result-2 rulesets as invalid was wrong, and must not be used to dismiss their non-interventions. The corrected fresh C++17 probe source is preserved alongside this record as `JSON-NATIVE-NAMES-001-probe.cpp`; build command: `g++ -std=c++17 $(pkg-config --cflags modsecurity) verification/gaps/JSON-NATIVE-NAMES-001-probe.cpp -o /tmp/native_names $(pkg-config --libs modsecurity)`, run command: `/tmp/native_names`. It loads one phase-1 JSON activation rule and one phase-2 target rule per independent transaction. With `@contains plum` for aggregate `ARGS_NAMES`, and `@contains ripe` for the other candidates, output was:

  ```text
  ARGS_NAMES load=2 body=1 hit=1 status=403
  ARGS_NAMES:grove.plum load=2 body=1 hit=0 status=0
  ARGS_NAMES:plum load=2 body=1 hit=0 status=0
  ARGS:grove.plum load=2 body=1 hit=0 status=0
  ARGS:plum load=2 body=1 hit=0 status=0
  ```

  All rulesets loaded two rules successfully; JSON body processing returned 1. Aggregate `ARGS_NAMES @contains plum` intervened, and the separately reported aggregate `ARGS @streq ripe` control in the earlier probe intervened. The tested named candidates did not intervene with the stated ordinary predicates; however, without first establishing selector semantics and matched positive controls for each selector, these misses do not establish what native effective nested names are or prove a mismatch. The evidence establishes aggregate values/names only. Native effective nested name/key syntax and Rust-vs-native named behavior remain unresolved, not proven mismatches. No unsupported native name is asserted. No external traffic or security inputs were used.
- **Boundary:** comparison is one synthetic nested object and one aggregate native ARGS value match using the installed v3.0.17 public C++ API. It does not cover scalar-key handling, empty/missing values, arrays, other depths, malformed JSON, or native-versus-Rust full behavior. No external traffic or security inputs.

## Follow-up: scalar-name construction and positive control

- **Unmodified reference source:** `/opt/modsecurity-3.0.17/src/request_body_processor/json.cc`, `JSON::addArgument` (lines 129–157): it concatenates each container's `m_name` into `path`; for map containers it appends `.`. At the leaf, it sets `data = getCurrentKey()`, then calls `m_transaction->addArgument("JSON", path + data, value, 0)`. For `{"grove":{"plum":"ripe"}}`, the ordinary nested-map path is therefore `grove.plum`. The argument construction supplies no `JSON` prefix and no separator other than the literal dot between map path components. `JSON` is the `orig` category argument, not part of the effective key.
- `Transaction::addArgument` in `/opt/modsecurity-3.0.17/src/transaction.cc` stores the passed `key` in `m_variableArgs.set(key, value, ...)`; this confirms `path + data` is the effective ordinary ARGS name.
- **Discriminating ordinary fixture positive control:** preserved source `JSON-NATIVE-NAMES-001-probe.cpp`; build: `g++ -std=c++17 $(pkg-config --cflags modsecurity) verification/gaps/JSON-NATIVE-NAMES-001-probe.cpp -o /tmp/native_names $(pkg-config --libs modsecurity)`; run: `/tmp/native_names`. The `ARGS_NAMES @contains plum` case is a positive control against the same nested fruit fixture: `load=2 body=1 hit=1 status=403`. This proves the aggregate name selector sees the expected ordinary nested key token. The earlier candidate-target probes remain negative and demonstrate that suffix-selective `ARGS_NAMES:<key>` / `ARGS:<key>` did not match these rules, but they do not contradict the key construction path and are not evidence of a different effective name. `ARGS_NAMES` aggregate contains names, whereas candidate selector syntax is not an inspection of a literal name string.
- **Conclusion:** Native construction establishes `grove.plum` with a dot-joined nested map path, no JSON prefix. Rust #203 uses dotted nested paths and its fixture's aggregate assertion uses the actual extracted name. No named-key semantic difference is established by these observations, so no production naming change is justified. This is a narrow source-and-API observation, not a claim of full native/Rust equivalence. Arrays remain outside this comparison.

## Follow-up: ordinary keyed ARGS lookup on vanilla v3.0.17

**Correction, 2026-12-18:** the earlier ARGS_NAMES claims in this file that aggregate unprefixed names matched, and that named prefixed JSON selectors missed, are superseded by the fresh run recorded in `ARGS-NAMES-JSON-001.md`. On the fresh corrected probe, aggregate `ARGS_NAMES` matches `json.fruit` / `json.grove.plum`; bare strings `fruit` / `grove.plum` do not. Named selectors `ARGS_NAMES:json.fruit` and `ARGS_NAMES:json.grove.plum` match; unprefixed named selectors do not. This agrees with current Rust tests. Arrays, duplicate names and error/body boundary cases were not freshly paired and remain outside the conclusion.

The previous conclusion above describes the raw key passed to `Transaction::addArgument`; it does not establish the public SecRule selector spelling for keyed `ARGS`. The fresh ordinary-selector probe below resolves that distinction without inspecting internal state. Environment: unmodified installed `pkg-config --modversion modsecurity` reports `3.0.17`. Reproduction:

```sh
g++ -std=c++17 $(pkg-config --cflags modsecurity) verification/gaps/JSON-NATIVE-NAMES-001-probe.cpp -o /tmp/native_names $(pkg-config --libs modsecurity)
/tmp/native_names
```

The five cases use the same phase-1 JSON processor activation and phase-2 `@streq ripe` rule (only selector/body vary). Raw output:

```text
top-level bare key selector=ARGS:fruit expected=0 load=2 body=1 hit=0 status=0
top-level prefixed key selector=ARGS:json.fruit expected=1 load=2 body=1 hit=1 status=403
nested bare leaf selector=ARGS:fruit expected=0 load=2 body=1 hit=0 status=0
nested prefixed leaf selector=ARGS:json.fruit expected=0 load=2 body=1 hit=0 status=0
nested complete path selector=ARGS:json.grove.fruit expected=1 load=2 body=1 hit=1 status=403
```

Thus on this vanilla public API, keyed `ARGS` lookup for JSON uses the `json.` prefix, and nested lookup uses the complete dot-joined path after that prefix. The expected-match cases are positive controls with the identical literal predicate; bare and incomplete selectors miss. Each ruleset reports two loaded rules and body processing succeeds. This is selector behavior, not evidence that `JSON` was included in the raw `addArgument` key. No production behavior conclusion is drawn for Rust here; existing Rust test coverage must remain intact. Synthetic ordinary fruit labels only; no corpus or external traffic.

## Reconciliation: selector conclusion and limits (2026-12-18)

The fresh paired evidence recorded in `ARGS-NAMES-JSON-001.md` supersedes this record's earlier tentative “no named-key semantic difference established” conclusion where it concerned selector spelling: on the tested scalar fixtures, native selector spelling is prefixed (`json.fruit`, `json.grove.plum`), while raw native argument construction remains the dotted unprefixed path passed with origin `JSON`. Rust matches those tested prefixed named selectors. There is no confirmed Rust/native difference for those tested top-level and nested scalar selectors. The fresh native output and Rust public test command are documented in the linked record.

No fresh paired boundary/error matrix was run. Arrays, duplicate names, nesting beyond the tested nested scalar, non-JSON input, absent body field, and empty body remain untested; this record makes no claim about their behavior or broader compatibility.
