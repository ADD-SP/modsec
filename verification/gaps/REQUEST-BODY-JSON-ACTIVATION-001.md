# Request-body JSON processor activation

- **Category/status:** Compatibility behavior; activation correction retained. Fresh T-2749 evidence excludes the old plain-key selector premise in the bounded tested cases; scalar-root projection omission confirmed and implemented, pending independent review. Broader JSON compatibility remains open.
- **Root cause:** The transaction constructor inferred `JSON` from `Content-Type: application/json`, while `ctl:requestBodyProcessor=JSON` was rejected as unsupported. This ran the limited flat-object parser on arbitrary/malformed bodies even when the host/native engine had not selected its JSON processor.
- **Behavior/effect:** JSON processing is selected by a matching phase-1 `ctl:requestBodyProcessor=JSON`, like URLENCODED's phase-1 selection; MIME alone does not opt in. An unselected `application/json` body such as `abcdef` remains ordinary body bytes and does not fail parsing. With explicit selection, valid flat-object JSON populates ARGS and malformed JSON remains an execution error. Existing implicit URLENCODED selection and no-files limit behavior are preserved. Processor choice remains transaction-local; each transaction starts from its own request.
- **Regression:** `request_fields::phase_one_ctl_selects_json_processor_but_json_mime_alone_does_not` tests selected valid JSON and unselected malformed body; the existing request-field extraction/depth cases now explicitly select JSON. `ported_phase_behaviors::non_file_limit_caps_urlencoded_but_not_plain_or_other_processors` retains the original MIME-only `application/json` `abcdef` case.
- **Reproduction:** `cargo test --workspace --locked`; targeted `cargo test -p modsec --test ported_phase_behaviors non_file_limit_caps_urlencoded_but_not_plain_or_other_processors`.
- **Native paired activation evidence (unmodified v3.0.17):** Public C++ `ModSecurity`, `RulesSet::load`, and `Transaction` APIs; reference reports `pkg-config --modversion modsecurity` = `3.0.17`. The supplemental controlled probe on PR discussion comment `7713188729` used `SecRuleEngine On`, `SecRequestBodyAccess On`, optional phase-1 `ctl:requestBodyProcessor=JSON`, phase-2 aggregate `SecRule ARGS "@streq apple" ... status:411`, and phase-2 `SecRule REQBODY_ERROR "@eq 1" ... status:422`. It POSTed `/`, `Content-Type: application/json`, accurate Content-Length, with valid `{"fruit":"apple"}` or malformed `abcdef`. Source artifact: `b7bb929d-587b-40c6-b83e-558a2fac28c2`; exact build/run command: `g++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe && /tmp/probe`. Raw outputs:
  ```
  ctl=0 body={"fruit":"apple"} load=2 headers=1 append=1 bodyproc=1 blocked=0 status=0
  ctl=0 body=abcdef load=2 headers=1 append=1 bodyproc=1 blocked=0 status=0
  ctl=1 body={"fruit":"apple"} load=3 headers=1 append=1 bodyproc=1 blocked=1 status=411
  ctl=1 body=abcdef load=3 headers=1 append=1 bodyproc=1 blocked=1 status=422
  ```
  Aggregate `ARGS` matches the valid JSON only when the processor is explicitly selected; the malformed selected case triggers the `REQBODY_ERROR` positive control. Neither rule intervenes for either body without ctl. All phase methods return 1. The result is limited to these two bodies and this configuration/transaction per case; it does not establish broad JSON semantics or automatic selection policy for other content types.
- **Separate named-selector mismatch (§5.5):** In the controlled ctl experiment in artifact `7f1c8f13-f302-4a95-ac73-825dec1d5776`, equivalent `ARGS:fruit @streq apple` and `ARGS_NAMES @streq fruit` controls did not intervene, while aggregate `ARGS @streq apple` did. The earlier probe/artifact `4d364f85-fb3c-45b3-bdb2-eb8a09b01cff` likewise used a named selector. These non-matches are not evidence that JSON failed to activate: the aggregate `ARGS` positive control proves activation for the bounded matrix. Rust named-key extraction remains a distinct compatibility discrepancy; do not conflate it with activation or claim native named-key parity.
- **Evidence limits:** No source instrumentation or external traffic. Native evidence is restricted to the above two bodies and rules; it does not establish parser internals, broad JSON semantics, automatic selection for other content types, or general malformed-data parity. The reproduction wrapper source is preserved as artifact `b7bb929d-587b-40c6-b83e-558a2fac28c2`, not in the repository.

## Transaction-local processor error signaling (T-247)

### Malformed nested object regression correction (T-326)

- **Original regression and failed local expectation:** At pre-correction head `1c8ac90d30ac4594d3159546f8710874ac296c00`, `request_fields::nested_json_objects_expose_native_argument_paths_per_request` asserted `malformed.process_request_body().is_err()` for the exact body `{"orchard":{"plum":}}`. This assertion was contradicted by the public v3.0.17 transaction behavior: selected JSON parser failure is exposed through `REQBODY_ERROR` and phase-2 rules, not as a failed host API return. Retaining `.is_err()` would codify an incorrect local API assumption.
- **Stronger same-input checks:** The regression now keeps the identical malformed bytes and explicitly selected JSON processor, checks a parser diagnostic and `request_body_error()`, requires no partially populated body arguments, and asserts the phase-2 `REQBODY_ERROR` rule denies with status 421/rule 209905. The existing typed parser-level malformed-input test (`request_body::tests::malformed_json_is_rejected`) remains; no parser or diagnostic assertion was removed. Existing native comparison in this entry uses unmodified v3.0.17 public `ModSecurity`/`RulesSet`/`Transaction` APIs and a phase-2 `REQBODY_ERROR` positive control (artifact `b7bb929d-587b-40c6-b83e-558a2fac28c2`, comment `7713188729`); its selected malformed body returned headers=1, append=1, bodyproc=1, intervention=1/status=422. The new local fixture differs in exact body and status/rule, so the native observation is evidence for the API behavior only, not claimed as a byte-for-byte paired run. This settles the erroneous `is_err()` expectation in favor of the behavior baseline, without dropping parser-level validation or partial-argument checks.
- **Reproduction:** `cargo test -p modsec --test request_fields nested_json_objects_expose_native_argument_paths_per_request -- --exact`.

### JSON depth-limit regression correction (T-326)

- **Original failing observation:** On `1c8ac90d30ac4594d3159546f8710874ac296c00`, `json_depth_limit_bounds_nested_object_fields` failed at its `.unwrap()` of `request_body_arguments()` on the limit=1 leg (line 276), rather than at the later `.is_err()` assertion. The unchanged limit=2 leg accepts the exact body `{"grove":{"plum":"ripe"}}` and yields `grove.plum=ripe`; limit=1's parser correctly emits `JSON object depth limit exceeded`, and transaction processing intentionally translates this into `Ok(Continue)` plus `REQBODY_ERROR`, a diagnostic, and no arguments. This was a test expectation/mapping defect, not an implementation depth-count defect.
- **Correction and checks:** The same fixture and limit=2 success assertion remain. The test now separately checks direct parser rejection at depth 1, then checks the public transaction's phase-2 rule-driven deny 421, error flag, and absent partial arguments. No depth or diagnostic check was removed. Targeted commands: `cargo test -p modsec --test request_fields json_depth_limit_bounds_nested_object_fields -- --exact`; `cargo test -p modsec --lib json_parser_extracts_flat_object_scalars_and_checks_depth`.
- **Independent root analysis:** Designer agent-780 inspected the parser event trace and control path, and ran a benign synthetic public-API probe at the failing SHA. Limit 2 returned `Ok(Continue)`, `error=false`, no diagnostic, and `Some(grove.plum=ripe)`; limit 1 returned `Ok(Continue)`, `error=true`, diagnostic `JSON object depth limit exceeded`, and `None`. The archived report and source are artifact `e71720d4-a535-4945-b2a5-72aa34e4a714`, SHA-256 `a36bcf81a1cfe3c4f314f343d6494eb1602bdff95234e0850d433d2fae3249a0`. No parser instrumentation was used.

- **Status:** Implemented; independent native comparison still required. This extends, rather than replaces, the activation evidence above.
- **Behavior:** `REQBODY_ERROR` is `0` until request-body processing reports a selected URLENCODED/JSON parser failure, and `1` afterward in that transaction. Phase-two evaluation sees the updated flag. A parser diagnostic remains available via `Transaction::request_body_error_message`; invalid directives/configuration remain load errors. No body and body-access-off paths do not set this parser-error flag. A fresh transaction starts clear.
- **Regression:** `request_fields::reqbody_error_rule_observes_selected_json_failure_in_phase_two` verifies phase-1 explicit JSON selection, malformed `abcdef`, the recommended `!@eq 0` condition, and a fresh valid transaction against the same ruleset. JSON extraction/depth regressions retain the parser diagnostic distinction.
- **Native comparison boundary:** Existing public native evidence in comments `7713188729` and `7713448177` establishes selected malformed JSON matching `REQBODY_ERROR` with the aggregate/selected controls documented above. This implementation's specific phase-return and diagnostic-accessor design has not been independently compared; do not infer that native exposes the same Rust diagnostic string or API.


## JSON argument paths and scalar roots (T-2749)

- **Discovery baseline:** 4bff7b2dfb254bfbd2fd28c54f1949606c565c62.
- **Fresh exclusion evidence:** With body {"fruit":"apple"} and explicit JSON
  processor selection, native v3.0.17 and baseline Rust both expose value apple
  through ARGS and ARGS:json.fruit, and name json.fruit through ARGS_NAMES and
  ARGS_NAMES:json.fruit. Plain ARGS:fruit does not match. Neither ARGS_POST nor
  ARGS_POST_NAMES receives JSON leaves. Without ctl no JSON projection occurs.
  Small nested-object, array, array-object and root-array variants also agreed.
  Thus the earlier unprefixed fruit non-match does not establish a current
  missing-selector implementation. Historical evidence above is retained,
  but its inference of a remaining named-selector mismatch is superseded for
  these cases.
- **Confirmed missing behavior/root cause:** Scalar root JSON was excluded by
  the Rust event dispatch's nonempty-container-path guard. Native selected body
  "apple" produces ARGS:json=apple and REQBODY_ERROR=0. Baseline Rust instead
  produces no arguments and REQBODY_ERROR=1. Native aggregate and selected values,
  aggregate and selected names, and error-flag rules distinguish both behaviors.
- **General fix:** Route every scalar event through the same leaf projection;
  a root leaf has name json, while object/array leaves retain their existing
  json-prefixed paths. Root completion and parser/trailing-input checks remain
  enforced. Strings, numbers, booleans and null use the same scalar conversion
  as container leaves. Activation, collection membership and depth counting
  for containers are unchanged. No rule/input-specific production behavior.
- **Fix source:** f7eaf050ece29c9a417c65c6ea95e400c3031e60; checked integrated
  engine at 08d31f211c4f5f7eb157ab4c1f3a407f3e11d032 (main
  577f0190215d9a3e0a09a4927f124c027159595a integrated).
- **Permanent regressions:** request_count target, module
  arguments::json_args_membership. Tests cover native path/name selectors,
  scalar strings/numbers/true/false/null/empty string/whitespace, public argument
  accessor, logdata, setvar visibility in a later rule, intervention, fresh
  transaction error isolation, malformed/trailing input, empty body, and no-ctl.
  Reproduce with cargo test -p modsec --test request_count json_args_membership --locked.
- **Evidence:** Artifact ab056bea-b193-43b8-985b-81d10868debb,
  T2749-json-projection-public-api-evidence.tar.gz, SHA-256
  b7e355c8e4b665d3f674882cd9c5ebd369cefcd8c2495245d656f6fcb569ce57.
  Includes exact rules/bodies, native C++ and Rust public client sources, commands,
  raw results, configuration/environment/version details, baseline observations
  and clean locked build log. The initial 208 attempted cases include 10 paired
  load rejections (not body execution) and 198 executed transactions. The
  extended post-fix 304-case matrix all loaded and executed and agreed on
  applicable phase completion, interventions and semantic message/logdata.
  Additional paired scalar action fixture verifies setvar, subsequent TX match,
  two messages and status 410. These are author checks, not independent evidence.
- **Limits/held:** No full JSON-conformance claim. Unicode/duplicate keys,
  arbitrary nesting/depth, malformed partial projection, exponent/numeric
  normalization and other grammar/configuration variants are HELD (not passed
  or compatible). Existing depth/malformed regressions remain; no official
  inputs or expectations changed. No audit delivery or unsafe/FFI behavior
  changed or established by this matrix. Independent native confirmation of
  this bounded fix is required before closing its scope; broad gap stays open.
