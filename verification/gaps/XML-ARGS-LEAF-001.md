# XML-ARGS-LEAF-001 — simple XML fruit leaf projection

Status: OPEN — native/Rust public phase-2 result differs for the tested ordinary leaf.
Category: semantic difference (root cause not established).
Scope: simple well-formed local XML fruit text only; no malformed XML, DTD/entities, external resources, or instrumentation.
Rust comparison SHA: `54e9ac0329861d1dcb7b1e60dc9b9923069eae8f`.

## Corrected paired evidence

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

Prior corrected pair `7723343517` used a repeated fruit body and named/aggregate predicates, but lacked a working native phase-2 control; it is retained only as historical/inconclusive evidence and is not the basis of this finding. Original initial single-fruit reports likewise lacked a reliable native result path. No root cause is yet inferred.

## Corrected native file-loader reproduction (T-632)

Used a real LF-terminated `/tmp/one.conf` and `RulesSet::loadFromUri("/tmp/one.conf")`, avoiding embedded-string escaping. `load=2` for each two-directive probe. Native version remains `pkg-config --modversion modsecurity` = `3.0.17`. `processURI("/fruit", "POST", "HTTP/1.1")`, `SecRequestBodyAccess On`, `Content-Type: application/xml`, phase-1 XML processor ctl, and the same body `<root><fruit>apple</fruit><fruit>pear</fruit></root>` were used. The phase-2 positive control `REQUEST_METHOD @streq POST` denied 403, and aggregate `ARGS @streq apple` denied 403. Keyed `ARGS:xml.fruit @streq apple`, `ARGS:fruit @streq apple`, `ARGS_NAMES:fruit @streq apple`, and `ARGS_NAMES:xml.fruit @streq apple` all continued. This isolates a native aggregate-vs-keyed distinction; it is not evidence that native failed to parse or expose the values. Single-leaf and attribute controls remain untested. Full C++ client and raw output preserved in the turn's scratch files `/tmp/native.cpp`, `/tmp/native.out` (source and raw output also attached as task artifacts).

Rust targeted tests on this working tree (`cargo test -p modsec --locked --test request_fields xml_parse_into_args`) pass (3 tests), and existing Rust behavior projects repeated values as keyed `xml.fruit` arguments and can match a keyed target. This confirms a narrow behavior difference, but its root cause/compatibility remedy is not established: simply deleting projected keys would contradict existing API behavior and the earlier feature scope, while relabeling to `fruit` is unsupported by the native keyed probe. No speculative production change was made. Next useful discriminant is native simple single leaf and XML-attribute cases with aggregate, keyed, and names predicates, then a root-cause-based adjustment preserving the already asserted behavior where appropriate.
