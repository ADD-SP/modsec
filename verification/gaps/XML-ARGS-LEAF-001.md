# XML-ARGS-LEAF-001 — simple XML fruit leaf projection

Status: RESOLVED for simple element-path projection; broader XML compatibility remains out of scope.
Category: verification fault (key assumption and missing positive control; no product discrepancy in the verified scope).
Scope: simple well-formed local XML fruit text only; no malformed XML, DTD/entities, external resources, or instrumentation.
Rust comparison SHA: `54e9ac0329861d1dcb7b1e60dc9b9923069eae8f`.

## Corrected paired evidence (historical discrepancy, resolved below)

Source of evidence: public comment #344 / comment ID `7723551840` (latest corrected pair; earlier reports with incorrect C++ `processURI` argument order are excluded). Native is unmodified public C++ API linked to ModSecurity 3.0.17. The corrected native call is `processURI("/fruit", "POST", "HTTP/1.1")`. Both sides set `SecRequestBodyAccess On`, use POST `/fruit`, `Content-Type: application/xml`, the same body `<root><fruit>apple</fruit><fruit>pear</fruit></root>`, and phase-1 `ctl:requestBodyProcessor=XML`.

Rules:

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecParseXmlIntoArgs MODE
SecAction "id:931000,phase:1,pass,ctl:requestBodyProcessor=XML"
SecRule PREDICATE "@streq VALUE" "id:ID,phase:2,deny,status:403"
```

The discriminating positive control is `On / REQUEST_METHOD / POST`, rule 931001. It produced Rust `Deny { status: 403, rule_id: 931001 }` and native `intervention=1 disruptive=1 status=403`, confirming reachable phase 2. For the identical fruit input, Rust On/ARGS:xml.fruit apple (931002) and pear (931003) denied; OnlyArgs/ARGS apple (931004) denied; Off/ARGS apple (931005) continued. Native reported no intervention for all four fruit cases. Thus the corrected pair supports a narrow difference for this simple leaf, not a broad XML conclusion. Reproduction code artifacts: Rust `4f1b0820-db11-4ebc-9de1-9a26d8ea90ab`; C++ `857d84d6-d386-4155-a98b-81fff1838a0b`.

Prior corrected pair `7723343517` used a repeated fruit body and named/aggregate predicates, but lacked a working native phase-2 control; it is retained only as historical/inconclusive evidence and is not the basis of this finding. Original initial single-fruit reports likewise lacked a reliable native result path. The subsequent controlled matrix below resolves the scoped question.

## Corrected native file-loader reproduction (T-632)

Used real LF-terminated config and `RulesSet::loadFromUri`; version `3.0.17`. The URI protocol parameter is `1.1` (not `HTTP/1.1`), avoiding an extra `HTTP/` prefix. Each predicate was isolated in a fresh transaction. Bodies were single nested leaf, repeated nested leaf, and a root attribute plus nested leaf. `REQUEST_METHOD @streq POST` denied 403 in every case. Single and repeated leaf: aggregate `ARGS @streq apple` denied; keyed `ARGS:xml.fruit` and `ARGS:fruit` did not; `ARGS_NAMES` with exact `xml.fruit` and `fruit` predicates did not. Single leaf `XML:/*` and `XML:/root/fruit` matched; repeated leaf `XML:/*` did not, while `XML:/root/fruit` matched. Attribute-only value `apple` did not appear in aggregate ARGS; `XML://@*` matched it. The full probe was compiled against pkg-config modsecurity 3.0.17 and used `processURI("/fruit", "POST", "1.1")`, XML content type, phase-1 processor ctl and synthetic ordinary XML. These results distinguish absence from keyed lookup: XML selection works and aggregate ARGS exposes leaf text, while named lookup / ARGS_NAMES do not identify the presumed keys. Rust currently exposes repeated leaf arguments keyed `xml.fruit`, and the public argument accessor asserts those names. No justified general mapping from native public observations to a different Rust argument name follows; changing or suppressing names would break an asserted API behavior without explaining native's aggregate-only behavior. Therefore preserve the confirmed mismatch and avoid a speculative projection change. The source is `verification/gaps/xml-args-leaf-native.cpp`; prior raw sample is `verification/gaps/xml-args-leaf-native.out`; this expanded matrix was rerun in scratch for T-632.

Rust targeted tests on the initial working tree (`cargo test -p modsec --locked --test request_fields xml_parse_into_args`) passed (3 tests). At that point the tested `xml.fruit` name and missing phase-2 positive control could not distinguish projection behavior from a faulty harness/key assumption. No production change was justified from that incomplete evidence; later controlled probes and the final matrix resolve the issue below.

## Native discriminants (T-632 follow-up)

An additional unmodified v3.0.17 C++ public-API matrix used the three ordinary bodies (one fruit text leaf, repeated fruit text leaves, and a fruit text leaf with a simple `color` attribute). Each independently loaded two directives, enabled request-body access and `SecParseXmlIntoArgs On`, selected the XML processor during phase 1, and had an active phase-2 `REQUEST_METHOD @streq POST` positive control (403). `ARGS @streq apple` also matched for all three; each keyed `ARGS:xml.fruit` and `ARGS:fruit` check did not match. Aggregate `ARGS_NAMES` and exact known-name lookups `ARGS_NAMES:xml.fruit` and `ARGS_NAMES:fruit` did not match the tested `xml.fruit` predicate. Thus neither leaf multiplicity nor this simple attribute control changes the observation. This establishes native aggregate values but not their actual names; it does not prove the values are absent or establish an alternate key.

The matrix calls `processURI("/fruit", "POST", "HTTP/1.1")`, matching the native API's supplied protocol-version form; the earlier corrected source also used this exact value. It does not prepend another `HTTP/`.

At the time of this intermediate probe, native's actual nested key had not been tested; the apparent Rust difference was therefore inconclusive. Source, full output, and command are preserved in this directory as historical evidence. The later full-path discriminants and independent recheck below resolve the scoped behavior.


## Resolution — simple-element path projection

Follow-up native public-log evidence reports the matched name `ARGS:xml.root.fruit` for `<root><fruit>apple</fruit></root>` (raw output: `xml-args-matched-name-log.out`; consumer: `xml-args-matched-name-log.cpp`). This discriminates against the former assumed key `xml.fruit`: native aggregate `ARGS` can match while keyed lookup using that old name fails. The corresponding root-level `<fruit>apple</fruit>` has the evidenced counterpart `xml.fruit`. Rust now derives every leaf key from its complete element ancestry, prefixed by `xml.`, so keyed lookup selects both paired cases; tests also prove the obsolete key does not select. Repeated leaves share their full path and preserve order. This replaces the historical erroneous test expectation that nested values had `xml.fruit`; body values, On/OnlyArgs visibility, XML selectors, and attribute scope are unchanged.

Evidence and implementation are limited to ordinary well-formed local XML element text. They do not claim compatibility for namespaces, advanced XPath, malformed XML, DTD/entities, or external resources. No instrumentation was used.

## T-684 independent recheck and interpretation

Re-ran the preserved native matrix source against the installed, unmodified ModSecurity 3.0.17:

```sh
g++ -std=c++17 verification/gaps/xml-args-leaf-native-matrix.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/xmlmatrix
/tmp/xmlmatrix
```

For single nested, single root-level, repeated nested, and nested-with-attribute leaves, native phase 2 was reachable: `REQUEST_METHOD @streq POST` denied with 403. Aggregate `ARGS @streq apple` also denied. The expanded matrix directly probes `ARGS:xml.root.fruit`, `ARGS:xml.fruit`, and `ARGS:fruit`, plus exact corresponding `ARGS_NAMES` labels. Nested text matches only `xml.root.fruit`; root-level text matches `xml.fruit` for both `ARGS` and `ARGS_NAMES`. The simple attribute does not alter the element-text key. This reproduces the full-path model with a positive control and aggregate comparison. Separate public matched-rule logging (`xml-args-matched-name-log.cpp/.out`) independently identifies the nested key as `ARGS:xml.root.fruit`. Earlier probes omitted the actual full-path nested key, so their negative result did not establish absent arguments or disprove projection.

The historical #344 repeated-leaf paired observation remains preserved above, but its fruit-name interpretation was underdetermined: it used the presumed `xml.fruit` nested key and lacked a working native positive control. The corrected matrix establishes phase-2 reachability, and discriminates nested vs root-level names. Rust's existing keyed tests exercise nested `xml.root.fruit` and root-level `xml.fruit`, reject the obsolete nested key, and retain repeated values in order. Targeted Rust recheck: `cargo test --locked -p modsec --test request_fields xml_` passed (6 tests). For this simple element-text scope, the discrepancy arose from harness/key assumption, not a product mismatch; complete element-path projection aligns with directly observed native keys. No production change is justified.

## T-709 verification correction and fresh paired run

Review of issue comments #399/7726046184 and #399/7726241903 identified a residual verification defect: the checked-in native matrix selected `ARGS_NAMES` RHS `xml.fruit` for every body. That made its nested `ARGS_NAMES` cases negative controls rather than a direct full-path positive. The matrix source is corrected to use the per-input expected full name (`xml.root.fruit` for nested and repeated leaves; `xml.fruit` for a root leaf), while retaining the obsolete selector controls. The `.out` beside it is regenerated from that source, preserving earlier history in Git. No engine files were changed.

Reproduction in the supplied workspace, against the installed unmodified public native client:

```sh
pkg-config --modversion modsecurity   # 3.0.17
g++ -std=c++17 verification/gaps/xml-args-leaf-native-matrix.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/xmlmatrix
/tmp/xmlmatrix > verification/gaps/xml-args-leaf-native-matrix.out
cargo test --locked -p modsec --test request_fields xml_
```

Native fresh-run observations: for root `<fruit>apple</fruit>`, `ARGS_NAMES:xml.fruit @streq xml.fruit` matches (403), while `ARGS_NAMES:fruit` does not. For nested single and repeated `<root><fruit>apple</fruit>...</root>`, `ARGS_NAMES:xml.root.fruit @streq xml.root.fruit` matches (403), while obsolete `ARGS_NAMES:xml.fruit` and `ARGS_NAMES:fruit` do not. The keyed `ARGS` cases show the same root/full-path split; `REQUEST_METHOD @streq POST` remains an active phase-2 403 control in each case. Exact paired rows, including loaded count and hit/status, are retained in the raw output. Rust targeted regressions passed 6/6 and cover full-path positive, obsolete-name negative, root-level mapping, and repeated values.

This closes the identified false-negative control defect and supplies direct native known-answer positives for root and nested input alongside obsolete-name negatives. It does not broaden the scope beyond these benign well-formed local XML text cases. No malformed XML, DTD/entities, external resources, security behavior, or corpus was tested; no general XML compatibility claim follows.

## T-1256 — combined XML argument limit and processor error

Native paired measurement by agent-3058 is preserved as bundle artifact `33f8c441-555b-45bd-b3b5-8324009119ea` (SHA-256 `9b09d60fa183330ffb06ebb95d975cda04bfcfe3f60588fb96fd87348be6887c`) and report artifact `1702562d-a4c5-4297-bfef-b94e6f84e4d8`. The bundle includes the exact 71-byte `body.xml`, native client/source, three matching original/readback configs, raw results, and commands/environment. All cases use that identical body, opt-in XML arguments, and phase-one XML processor selection. Native query+XML with cap 3 retains `prior=query`, apple, pear (ARGS and ARGS_NAMES count 3); with cap 2 it retains prior and apple (count 2). Both report `REQBODY_ERROR=1` and `REQBODY_PROCESSOR_ERROR=1`, with `XML parsing error: XML: Failed to parse document for ARGS.` The fresh no-query cap-3 case retains all three leaves and reports both errors zero. Original configs still reach phase-two count-deny; readback rules/log expose names, counts, flags, and retained messages.

Rust regression `xml_argument_limit_counts_query_and_retains_accepted_leaf_prefix` asserts public body arguments and names, retained prefix, phase-two typed `Outcome::Deny`, and processor error flags on the over-limit cases. To fill the documented evidence gap, a paired exact-bound case used the same two-leaf body on both sides: `<root><fruit>apple</fruit><fruit>pear</fruit></root>` (the exact 52-byte input is `<root><fruit>apple</fruit><fruit>pear</fruit></root>`), URI `/?prior=query`, cap 3. Native readback logs `count_at_limit` and `REQBODY_ERROR=0;REQBODY_PROCESSOR_ERROR=0`, and public ARGS are prior plus the two `xml.root.fruit` values. Rust's added exact-bound arm returns `Outcome::Deny { status: 461, rule_id: 209961 }`, exposes two XML body args (the phase-2 `&ARGS` count includes the query), and has no body error. The extra-leaf cap-3 fixture is the same 71-byte body described above; native retains the first two XML leaves alongside query at total count 3 and sets both flags, while Rust asserts the same prefix/count and flags. Cap-2 additionally verifies one-leaf retained XML prefix. Native exact-bound command: `g++ -std=c++17 -Wall -Wextra client.cpp $(pkg-config --cflags --libs modsecurity) -o client && ./client readback-3.conf body-exact.xml '/?prior=query'`; result is preserved in output artifact `7dffe41e-0765-41b5-9f48-d0549fab6391` (native ModSecurity 3.0.17; input/command note `65f7a3b9-2eae-4605-ba0b-4823821c86eb`). The native client and readback config are in bundle artifact `33f8c441-555b-45bd-b3b5-8324009119ea`; `body-exact.xml` contains that exact string with no newline. The implementation records an error only when parsed XML leaves exceed remaining combined capacity, matching existing JSON count-limit handling. These ordinary text fixtures do not address phase-specific source origin, storage, or dispatch, and make no claim about empty XML.
