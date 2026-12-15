# T-811 / PR #459: native valid JSON object-field array evidence

Scope: native-only design evidence. No Rust was compiled, executed, or inspected; no PR review; no repository, installed engine, or official source changes; no corpus, live HTTP, malformed JSON, attacks, or instrumentation. All transactions are in-memory synthetic fruit labels through installed C++17 public headers. Workspace HEAD is provenance only, not a tested Rust revision.

## Reproduction and provenance

Run sh reproduce.sh in this extracted directory in the prescribed environment. It compiles probe.cpp with:
g++ -std=c++17 -Wall -Wextra -pedantic probe.cpp $(pkg-config --cflags --libs modsecurity) -o probe
and invokes ./probe > raw.txt 2> stderr.txt. summarize.py checks/compresses raw output; summary.json preserves ordered names, values and actual matched rule IDs/messages by transaction; checks.txt is the check result.

Runtime identity: ModSecurity v3.0.17 (Linux); pkg-config 3.0.17, /usr/local; Debian 13, GCC 14.2.0. Detailed versions, link resolution, environment, SHA256, and dependency packages in provenance.txt. Tarball SHA256 matches mission:
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
Installed and original build library SHA256 both:
e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0.
verify-origin.py compared 481 archive source/header files against the official build tree: zero differences; 24 installed public headers equal archive bytes. One archive header is not installed (rules_properties.h), explicitly listed. Optional configure records are included. No instrumentation or private header use.

## Configuration and lifecycle

One ruleset is loaded once, reused for ten fresh Transactions in the recorded sequence. Explicit SecRuleEngine On, SecRequestBodyAccess On, SecResponseBodyAccess On, SecAuditEngine Off; phase-1 SecAction ... ctl:requestBodyProcessor=JSON. Input headers include Content-Type application/json, exact Content-Length, Host local.test. Public process calls: connection, URI POST /fruit, add headers, request headers, append request body, request body, read variables/intervention, response headers/body, logging. No sockets used.

Final ruleset load returns 28 with empty parser error. For all ten transactions, stages/add headers/append return 1, processor reads JSON after phase 1 and body processing; REQBODY_ERROR and REQBODY_PROCESSOR_ERROR are "0"; both error-message variables resolve absent; intervention returns 0, status 200, disruptive 0. Original server log callback text is retained verbatim. Non-deterministic transaction IDs/timestamps/addresses are NOT normalized in raw evidence.

## Actual public observations

Below, pairs are in AnchoredSetVariable::resolve order. ARGS_NAMES exposes the same sequence, each key and value equal to the argument name. ARGS_POST and ARGS_POST_NAMES are empty throughout (observation only; no source-membership change proposed).

- Baseline {"fruit":"apple","color":"green"}:
  json.fruit=apple, json.color=green.
- Scalar list {"fruit":["apple","pear","plum"]}:
  json.fruit.array_0=apple, json.fruit.array_1=pear, json.fruit.array_2=plum.
- Scalar types {"fruit":["apple",17,2.50,1e2,true,false,null,""]}:
  same indexed prefix, values in order "apple", "17", "2.50", "1e2", "true", "false", "", "".
  Decimal/exponent spellings preserved. Null is present as an empty-valued leaf, not omitted; empty string is also present.
- Empty {"fruit":[],"color":"green"}: only json.color=green. No fruit parent or indexed leaf.
- Object entries {"fruit":[{"label":"apple","color":"green"},{"label":"pear"}]}:
  json.fruit.array_0.label=apple, json.fruit.array_0.color=green, json.fruit.array_1.label=pear.
- Nested arrays {"fruit":[["apple","pear"],["plum"]]}:
  json.fruit.array_0.array_0=apple, json.fruit.array_0.array_1=pear, json.fruit.array_1.array_0=plum.
- Mixed {"fruit":["apple",{"label":"pear"},["plum"],"peach"],"color":"green"}:
  json.fruit.array_0=apple, json.fruit.array_1.label=pear, json.fruit.array_2.array_0=plum, json.fruit.array_3=peach, json.color=green.
- Empty elements {"fruit":[[],"apple",{},"pear"]}:
  json.fruit.array_1=apple, json.fruit.array_3=pear. Empty containers consume an index but emit no leaf.
- Reuse baseline repeats exactly the original two baseline pairs.
- Reuse {"fruit":[]} has zero arguments and names; no prior data leaks.

## Matching, negative outcomes and order caveat

Full rules and matched logs are in raw.txt, IDs per transaction in summary.json. Ordinary @streq rules confirm indexed scalar, lexical numeric, object-leaf and nested-array lookup. @rx ^$ confirms empty-valued null and string leaves exist and match. &ARGS:<path> @eq 0 confirms absent parents/containers. Wrong dotted-numeric path json.fruit.0 never matches its apple equality probe; its absence probe matches all transactions. Parent json.fruit=apple only matches baseline/reuse-baseline, not arrays. These are actual rule results, not inferred from dumps.

Collection-wide @rx .+ log messages are deliberately labelled ARG_MATCH_SUMMARY and NAME_MATCH_SUMMARY, NOT first match. Their reported MATCHED_VAR is the last successful value in these examples: scalar-list reports array_2/plum; scalar-types value rule reports array_5/false (last nonempty), while name rule reports array_7; object and nested examples report their final leaf; baseline reports json.color. Do not interpret the single logged MATCHED_VAR as first-match or proof of every internal evaluation step. Full host-readable resolver/name sequence is measured separately; internal iteration algorithms are out of scope.

## Preserved exploratory steps and limitations

discovery.cpp and discovery-raw.txt preserve initial public discovery. Its messages were initially named FIRST_ARG/FIRST_NAME; that label was incorrect, and final probe corrects the label without changing the observed semantics. empty-streq-load-error.txt preserves an unsuccessful rule spelling (@streq with empty operand, load -1); final harness uses accepted @rx ^$ for empty values. No malformed body was used. Initial origin check encountered a noninstalled archive header; final origin script explicitly lists it instead of treating all archive headers as installed public headers.

Only ten fixed valid object-root synthetic cases were measured, with explicit activation and one-body append. No proof for arbitrary JSON, malformed input, depth/size limits, root-type behavior, duplicate keys, escaping, other processors, disabled activation, persistent state, concurrency, Rust compatibility, or engine implementation is claimed. This is sufficient native evidence for the measured object-field indexed-path subset, not a paired Rust comparison or a PR approval.

## Paired Rust regression

The Rust implementation is covered by `crates/modsec/tests/request_fields.rs` in `phase_two_json_body_arguments_and_errors_are_transaction_local`. It now checks ordered names and byte values for scalar/string, integer, decimal, exponent, bool, null, empty-string, object-member, nested-array, and empty-array cases; it asserts Continue/no body error and no empty-array parent. The same ten valid root-object cases are in the native report/probe summarized above, including lifecycle reuse and ordinary matching. Native values and names align for this tested projection subset. Rust command: `cargo test -p modsec --test request_fields --locked` (71 passed).

Native raw artifacts and harness are preserved as artifact `605eafc8-5b55-4a4a-a269-6e3265bd1b10` (SHA-256 `c740e69464b7fbda974925eec3a1aef579ee15f885b2e991931539a39be34e79`); report artifact `5955523c-2013-4749-915f-2db2ad2e79b7`. Native probe scope is ten fixed valid object-root synthetic cases, no malformed input, arbitrary JSON, other processors, source-membership behavior, persistence, concurrency, or Rust runtime. Probe's ARGS_NAMES order/value is observed, but its rule-match summary's MATCHED_VAR is the last successful collection match, not proof of per-iteration internals.
