# T-1185 native measurement (participating design, not independent verification)

## Fixed fixture and configuration

Reference: unchanged local ModSecurity v3.0.17; no reference source edits or instrumentation.
The single XML leaf was copied from the existing Rust full-path fixture in `crates/modsec/tests/request_fields.rs`: `<root><fruit>apple</fruit></root>`.
Every transaction uses public `processURI("/fruit", "POST", "1.1")`; there is no query component. Earlier `?query=pear` observations are retained in the original `*.raw.txt` files as historical, non-comparable evidence (the current reproduction rewrites `*.reproduced.txt`).
The request body has no trailing newline.
Request Content-Type and Content-Length are set explicitly.
Rules enable SecRuleEngine and SecRequestBodyAccess, disable response-body access and audit logging, and use only pass/log or pass/nolog actions.
A phase1 action selects the processor.
The two XML settings are `SecParseXmlIntoArgs On` and `OnlyArgs`.
All exact rules and bodies are included as `.conf`, `.body`, and `.type` files.
The form control body is `xml.root.fruit=apple` with URLENCODED processor.
The JSON control body is `{"root":{"fruit":"apple"}}` with JSON processor.
The form/JSON controls do not alter XML settings, URI, response, or action types.
The JSON keyed/full-name predicates use its observed native `json.root.fruit` name.
`initial-json-key/` preserves the first JSON run, which incorrectly assumed `root.fruit` without the native prefix; it is not the final keyed comparison.

## Native observations

Each following observation holds separately in phase2, phase3, and phase5, for both XML settings, unless stated otherwise.

XML combined ARGS contains only `xml.root.fruit=apple` (count 1).
XML ARGS_NAMES contains only the full name `xml.root.fruit` (count 1).
XML combined ARGS matches `@streq apple`.
XML keyed `ARGS:xml.root.fruit` matches `@streq apple`.
XML short keyed `ARGS:xml.fruit` does not match `@streq apple`.
XML ARGS_POST has count zero.
XML ARGS_POST does not match `@streq apple`.
XML ARGS_COMBINED_SIZE is `19.000000` (the key plus value byte count).
XML public host collection readback agrees with these rule observations.
XML host ARGS_COMBINED_SIZE readback is `19.000000`.
XML host REQBODY_ERROR is `0`.
XML On and OnlyArgs give identical measured argument outcomes.

Form combined ARGS contains only `xml.root.fruit=apple` (count 1).
Form ARGS_NAMES contains only `xml.root.fruit` (count 1).
Form ARGS_POST contains `xml.root.fruit=apple` and has count one.
Form ARGS_COMBINED_SIZE is `19.000000`.
Form rule matching and public host readback agree.

JSON combined ARGS contains only `json.root.fruit=apple`.
JSON ARGS_NAMES contains only `json.root.fruit`.
JSON ARGS_POST has count zero.
JSON ARGS_COMBINED_SIZE is `20.000000`.
JSON rule matching and public host readback agree.

All six final rule sets load successfully with return value 28.
Every recorded process-stage return is 1.
Every intervention readback has present=false, disruptive=false, and status=200.
All six final clients exit zero.
All six final stderr streams are empty.
No normalization was applied to the retained raw output.
Each snapshot prints all retained public `m_rulesMessages`, so earlier messages repeat; repetitions are not additional rule executions.

## Reproduction and evidence

Extract this archive to `/tmp/t1185-native` for exact original absolute fixture paths.
Run `cd /tmp/t1185-native && ./reproduce.sh`.
The command compiles `client.cc` with `g++ -std=c++17 -O2 -Wall -Wextra` and `pkg-config --cflags --libs modsecurity`.
It then runs `./client /tmp/t1185-native/xml-On` and the five sibling stems.
The standalone client accepts a stem and reads `<stem>.conf`, `<stem>.body`, and `<stem>.type`.
The tracked `*.raw.txt` files are the earlier query-bearing original outputs, explicitly non-comparable; current no-query reference output is in `*.reproduced.txt` and `*.reproduced.stderr.txt`. `rust-query-prior-attempt.noncomparable.raw.txt` preserves the prior Rust trace, and `rust.raw.txt` is the current paired no-query regression output.
`environment.txt`, `reference-config.log`, and `reference-provenance.txt` preserve environment/build/provenance.
`check_reference.py` compares relevant source/header files to the canonical tarball and installed library to the reference build library.
It found no mismatches among 926 source files and 24 installed public headers.
The installed library equals the library in the reference build directory.
Canonical tarball SHA256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Runtime whoAmI reports `ModSecurity v3.0.17 (Linux)`.

Public host readback uses installed transaction fields and their public resolve methods.
Returned VariableValue copies are deleted after reading, following the public implementation ownership pattern.
Rule-message readback uses `modsecurity/rule_message.h`, `m_rule.m_ruleId`, `m_message`, and `m_data`.
There are no production-code changes, dependency introductions, parser changes, network transactions, or security cases. The repository holds these fixtures and records the regression measurement.
The native source's Apache-2.0 license and SECURITY.md are preserved for provenance; no dependency admission or advisory-clean claim is made by this measurement-only artifact.
This is not Rust verification, a complete XML compatibility claim, or an independent comparison.
The Rust result in `rust.raw.txt` is from the permanent regression `xml_projected_arguments_survive_later_phases_and_host_readback`, using the same body and literal `/fruit` URI (no query). It exercises `SecParseXmlIntoArgs On` only; it does NOT independently exercise `OnlyArgs`, nor does its rule set duplicate the native complete observation matrix. `reproduce.sh` reruns the Rust test and byte-compares its test output to `rust.raw.txt`, so source, test invocation and trace are linked and reproducible. Rust asserts phase-2 combined byte size, phase-3 argument-name matching, and host ARGS readback after phase 5; the trace captures phase-2 denial, phase-3 continuation, and phase-5 host readback. It does not establish phase-5 rule dispatch or Rust results for every native ARGS/ARGS_NAMES/ARGS_POST/size dimension. Native per-setting results remain separately preserved for On and OnlyArgs. Narrow paired evidence to the Rust On-mode regression assertions; do not claim a complete two-setting paired matrix. Earlier query-bearing outputs and the mixed-source attempt are explicitly not comparable and must not be used to infer this XML-only behavior.
Empty leaves, XML selectors, malformed inputs, explicit host-provided arguments, concurrency, and other content types are not measured.
