# T-2125 participating Designer author evidence: BEFORE

This is participating author/design evidence, **not independent verification**.
Task workspace.base and actual clean disposable source checkout HEAD:
`566fdab901746cb2ff8de91ad4d753f0191ac9a6`.
Product checkout was untouched. Only a disposable example was added to the clone
at `/tmp/t2125-before`; the evidence and synthetic log sink live under
`/tmp/t2125-evidence`. The same physical configuration and inputs.tsv files
are passed to both clients. Their hashes are recorded for every execution.

## Public origin and reconstruction

Read the complete public #1032 discussion, through next_offset=null, including
comment 7793323449 (full body saved here). It explicitly records initial
`SecAuditLogFormat Native` reference acceptance versus Rust rejection, and
successful A/Z comparison only after omitting that directive. Its original
fixture/source bytes are not supplied in the public body. This run reconstructs
the described facts rather than claiming recovered byte-identical originals:
Serial, AZ, the explicit Native at line 4, OPTIONS URI `/basket/apricot?slot=9`,
Host basket.invalid, X-Harvest apricot/mulberry, supplied identities basket-E.42 /
basket-F.73, connection 198.51.100.41:7241 -> 198.51.100.42:8087, response 202
HTTP/1.1 Content-Type text/plain, phase 1/5 ordinary pass/log fruit rules
95861/95862. Nonlogging method/URI predicates 95863/95864 are retained as
inputs but their matches are NOT inferred from retained messages.

No traffic, disruptive actions, intervention calls, suite/scenario/corpus,
credentials, instrumentation or reference modifications. Both clients compile
from supplied source. Native uses pkg-config modsecurity and public processURI
(uri, method, version), and public tx.m_rulesMessages. Rust uses public
Engine.load, tx.messages(), phase calls and serialize_audit_serial. No internal
Rust representation is inspected. There is one phase-5 invocation per tx.

## BEFORE measured results

23 shared configuration files, 46 engine executions. All clients exit zero
including rejected loads (acceptance is separately recorded, never inferred from
process exit). A successful native load returns rule count 4. No return=1 is
interpreted as absence of intervention. Only ordinary pass/log rules are used.

* Omitted format: both accept. Native writes two actual A/Z records (positive
  apricot AND negative mulberry); Rust returns two explicit serializations.
  Their normalized physical bytes and ordered message rule IDs agree.
* Native/native/NATIVE/nAtIvE, lowercase directive, duplicate Native: reference
  accepts and emits two A/Z records, Rust rejects unsupported directive syntax.
* Off, RelevantOnly, rule engine Off plus RelevantOnly: explicit Native still
  accepted reference/rejected Rust. Omitted counterparts are accepted by both,
  emit 0/1/0 records respectively, agree in normalized bytes/message order.
  In audit Off, the positive still retains phase-1 and phase-5 messages;
  rule engine Off retains none. Negative RelevantOnly emits no record.
* Missing argument, unknown Fruit, quoted "Native", unclosed quote, extra
  argument and Native then Fruit: BOTH reject. Reasons are in full raw outputs;
  reference quoted argument errors on QUOTATION_MARK expecting JSON or NATIVE.
* JSON/json accepted by reference and physically produce JSON (two actual
  newline JSON records), not Native. Rust rejects these. JSON then Native
  selects Native on reference; Native then JSON selects JSON. Both sequences
  reject in Rust BEFORE. These remain capability/admission controls, not a
  request to implement JSON or silently treat it as Native.

Raw output and native physical files are retained per configuration, including
stderr and Rust structured message Debug records. Normalization changes ONLY
native/Rust A/Z token content and entire timestamp/offset content, retaining
hyphens, brackets, all separators, identities, connection values and record
ordering. Native clock output is not replayed/injected; Rust context is explicitly
synthetic fruitbnd / 17/Dec/2026:12:00:00 +0000. Thus this proves physical
serialization agreement modulo those declared host-context values, NOT raw byte
identity or automatic clock parity. JSON raw records are retained and format
counted; no normalized JSON parity is asserted. Missing records remain missing.

`comparison.json` contains observed acceptance, records, physical normalized
records, raw return strings and ordered message IDs. `assertions.txt` is the
separate assertion result: assertions validate these observations and positive/
negative/disabled controls, not that all observed admission differences pass a
compatibility criterion. Cross-engine acceptance mismatches remain explicit.

## Reproduction and checks

In the supplied reference image, restore this source-only directory at the exact
path `/tmp/t2125-evidence` (fixture paths are deliberately physical and absolute).
Create a disposable source clone of the fixed revision, then:

```
bash /tmp/t2125-evidence/run.sh before /tmp/t2125-before 566fdab901746cb2ff8de91ad4d753f0191ac9a6
python3 /tmp/t2125-evidence/assertions.py before
```

The original measured source compile steps were equivalent to run.sh; build logs
are preserved individually. C++ compile passed with C++17 -Wall -Wextra -Werror
and installed pkg-config flags. Rust `cargo build --locked -p modsec --example
format_probe` passed. 46 client executions passed process execution checks;
normalizer and scoped observation assertions passed. These are local evidence
clients, not production tests. No product test suite, Clippy, formatting, coverage,
Miri, performance or advisory/dependency admission check was performed here.
Versions/link target/archive and lock hashes are in allowlisted environment.txt;
no process environment dump was collected. pkg-config/runtime both v3.0.17,
linked /usr/local/lib/libmodsecurity.so.3. Official source archive SHA matches the
mission value. The supplied unmodified installation was used without rebuilding;
installation bit-level provenance beyond the documented archive/runtime/link
checks is not independently established.

Native writes its configured local synthetic sink automatically; Rust does not
create it and returns explicit bytes instead. runs.json records existence and
size for both. No automatic sink parity, general audit parity, unsupported audit
sections/formats, automatic identity, repeated logging, error callback parity,
clock parity, concurrency or production behavior outside these inputs is claimed.
AFTER remains pending a concrete exact production checkpoint request; physical
fixtures/inputs are preserved unchanged for it.
