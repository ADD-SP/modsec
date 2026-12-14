# JSON-NATIVE-NAMES-001 — nested JSON effective argument names

- **Category/status:** unresolved native naming comparison; no compatibility claim. Arrays remain outside #203's implementation scope.
- **Reported:** PR #203, review comment 6340119864; assigned follow-through 6340119864.
- **Rust behavior:** #203's public-Engine cases match nested object scalar values and use dotted path `grove.plum` for the `{\"grove\":{\"plum\":\"ripe\"}}` synthetic body. Its aggregate argument-name assertion uses the actual extracted name. This documents Rust behavior only.
- **Reference environment:** `pkg-config --modversion modsecurity` => `3.0.17`; flags from `pkg-config --cflags --libs modsecurity` => `-I/usr/local/include -lmodsecurity`. Reference source `/opt/modsecurity-3.0.17` was inspected, including `test/test-cases/regression/variable-ARGS_NAMES.json` (native POST rule targets aggregate `ARGS_NAMES`).
- **Successful public-API probe (aggregate value control only):** C++17 probe compiled with `g++ -std=c++17 $(pkg-config --cflags modsecurity) /tmp/native.cpp -o /tmp/native $(pkg-config --libs modsecurity)` and ran `/tmp/native`. Rules were `SecRuleEngine On`, `SecRequestBodyAccess On`, phase-1 `SecRule REQUEST_HEADERS:Content-Type "@contains application/json" "id:99,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON"`, and phase-2 `SecRule ARGS "@streq ripe" "id:1,phase:2,deny,status:403"`. Public `RulesSet::loadFromUri` returned 3; for body `{\"grove\":{\"plum\":\"ripe\"}}`, `processRequestBody()` returned 1 and `intervention()` returned true, status 403. This confirms native aggregate ARGS includes the nested scalar value with explicit phase-1 JSON activation. It does not reveal effective argument name/key.
- **Named-key attempts and limitation:** attempted native controls for `ARGS_NAMES`, `ARGS_NAMES:grove.plum`, `ARGS_NAMES:plum`, `ARGS:grove.plum`, and `ARGS:plum`, with ordinary `@streq` and the same phase-1 JSON activation. Earlier attempts were invalid: one config returned load result 2 and a follow-up generated-config probe did not compile due to C++ quoting. A fresh C++17 public-API probe was then written to `/tmp/probe.cpp`, compiled with `g++ -std=c++17 $(pkg-config --cflags modsecurity) /tmp/probe.cpp -o /tmp/probe $(pkg-config --libs modsecurity)`, and run with `/tmp/probe`. It constructed each target as an ordinary phase-2 `@streq` rule against the body `{"grove":{"plum":"ripe"}}`; output was:

  ```text
  ARGS_NAMES load=2 body=1 hit=0 status=0
  ARGS_NAMES:grove.plum load=2 body=1 hit=0 status=0
  ARGS_NAMES:plum load=2 body=1 hit=0 status=0
  ARGS:grove.plum load=2 body=1 hit=0 status=0
  ARGS:plum load=2 body=1 hit=0 status=0
  ```

  This run also failed to obtain valid named observations: all five loads returned 2, so absence of intervention cannot be interpreted as a negative key match. Although compilation succeeded and body processing returned 1, rules were not successfully loaded. Therefore native nested effective naming, key syntax/matching and Rust-vs-native named behavior remain unverified. No unsupported native name is asserted; the limitation is reproducible with the command and output above. Aggregate `ARGS` control is valid separately, as described above. No external traffic or security inputs were used.
- **Boundary:** comparison is one synthetic nested object and one aggregate native ARGS value match using the installed v3.0.17 public C++ API. It does not cover scalar-key handling, empty/missing values, arrays, other depths, malformed JSON, or native-versus-Rust full behavior. No external traffic or security inputs.
