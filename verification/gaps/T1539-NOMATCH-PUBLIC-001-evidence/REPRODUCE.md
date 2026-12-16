# Author-side paired public consumers for PR #810

Product: `f4907486101f7aa2627a7a2b40e00e17045fc91d`, task T-1546.
Created and measured by agent-3704 for the author, not independent verification.
Reference: unmodified installed libmodsecurity v3.0.17, public C++ API only.
Original public source: ADD-SP/modsec #802 comment 7758182715, final four-rule
minimal fixture. Review addressed: #810 review 6364491530.

## Inputs and scope

`four.conf` contains exactly those four SecRules, byte-for-byte copied from the
public comment, preceded by Engine On, RequestBodyAccess On, AuditEngine Off.
`adjacent.conf` separately adds the ordinary GET method and /textile-check URI
controls from the author's regression (six SecRules, not called four).
Both clients read the same physical rules file and inputs.tsv. Inputs contain
case label TAB comma-separated hex values, with '-' meaning absent and an empty
field meaning one present empty value. Both always add Host synthetic.local.
Each fixture is loaded once per process, followed by eight fresh transactions in
file order: both published label cases, ordinary linen, linen+satin, present
empty, missing, fresh velvet and fresh missing. Both positive and negated rules
are present in each fixture. Native processURI receives URI, method, version in
that order. No input is an attack case; no external test traffic.

## Reproduce

Use the supplied environment from mission Appendix A, and a product repository
containing the fixed SHA. Unpack this evidence directory as $E, choose empty $P:

```sh
git archive f4907486101f7aa2627a7a2b40e00e17045fc91d | tar -x -C "$P"
cp "$E/fixed_four.rs" "$P/crates/modsec/examples/t1546_fixed_four.rs"
c++ -std=c++17 -Wall -Wextra "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t1546-native
for fixture in four adjacent; do
  /tmp/t1546-native "$E/$fixture.conf" "$E/inputs.tsv" > "$E/native-$fixture.stdout" 2> "$E/native-$fixture.stderr"
  (cd "$P" && cargo run -p modsec --locked --example t1546_fixed_four -- "$E/$fixture.conf" "$E/inputs.tsv") > "$E/rust-$fixture.stdout" 2> "$E/rust-$fixture.stderr"
done
python3 "$E/normalize.py"
```

Actual scratch paths: E=/tmp/t1546-pair/evidence, P=/tmp/t1546-pair/product.
Actual native output binary was /tmp/t1546-pair/native. Source copy produced by
`git archive HEAD` after primary HEAD was verified equal to the fixed SHA.
Primary repository remained unchanged; scratch example only, no dependencies
added/updated and no lockfile modifications. No executables in this bundle.

## Results

All four final consumer invocations exit 0. Both native loads accept (4 and 6
rules respectively, empty parser errors). Rust loads accept both. Ordered IDs
AND message text AND phase numbers match independently parsed raw outputs for
all 8 cases per fixture, 16 paired transactions total. See separate per-engine,
per-fixture normalized JSON and comparison TSV. Actual phase-2 messages are
observed after processRequestBody, not predicted from expected final values.

Four-rule core:
- literal-single: phase 1 815391 negative textile; phase 2 815394 rejected readback.
- literal-plus-satin: phase 1 815391 negative textile, 815392 positive textile;
  phase 2 815393 accepted readback.
- ordinary linen, ordinary pair, empty and fresh velvet: phase 1 815392 positive
  textile; phase 2 815393 accepted readback.
- missing and fresh missing: no messages, showing no TX carry-over.

Adjacent fixture additionally emits 815390 method control first and 815395 URI
control last in phase 1; phase 2 readbacks follow these, not before URI control.
This corrects the chronological ordering described in some earlier public prose.
Native phase returns are all 1; actual native intervention() is false with
status=0, disruptive=0 from a zero-initialized output structure. Rust phase
returns are all Continue. Native connection and URI returns are 1. Return codes
are retained as engine-specific observations, not equated mechanically.
Rust-only TX readouts are supplementary; paired TX evidence is the downstream
phase-2 rule messages on both sides. Native m_rulesMessages is accessed through
public modsecurity/rule_message.h; raw errorLog strings also preserved. No
instrumentation or source changes in reference. Audit sink comparison excluded
(audit disabled), no response phases/body/capture/persistence/intervention rules
are exercised. This narrowly demonstrates parity for these public fixtures,
not full compatibility or an independent review conclusion.

## Normalization and check ledger

Raw stdout and stderr are retained separately for each engine and fixture.
normalize.py independently parses each stdout; only case, phase, ordered rule ID,
message text, raw phase return and native intervention tuple are retained. Native
errorLog timestamps, unique IDs, paths and host formatting are not compared;
raw stderr preserves these and associates each message with case and phase.
No message order changes, no sorting/deduplication and no inferred native TX.

- Rust standalone compile/run: `cargo run -p modsec --locked --example t1546_fixed_four -- ...`
  normal dev configuration, both fixtures exit 0. stderr records compilation.
- Native standalone compile: command above, final exit 0 with empty build log.
  An intermediate attempt to add intervention logging used an overbroad textual
  edit in scratch and failed to compile; diagnostics retained as
  native-build-attempt2-failed.log. Fixed locally and rebuilt, then both final
  native runs repeated successfully. No failed-build result counted.
- Normalizer initially assumed status=200; actual zero-initialized native
  intervention reports status=0. Corrected assertion to measured status=0 and
  reran successfully. This did not change either client or inputs.
- Product cargo build/test/Clippy/fmt commands were not separately run here;
  no passes claimed. This task supplies measured consumer runs, not production
  checks or independent regression verification.

## Sources, licenses, advisory metadata

Recorded compiler/runtime/library identity in environment.txt, reference Apache
2.0 and product license/source entries in origin.txt. Pinned official archive
hash matches mission Appendix A; installed source scanner/parser/operator and
license files match archive bytes (source-identity.json). Shared installed library
hash and dynamic loader paths recorded. Reference is used only offline for this
comparison, never production. Public advisory metadata (IDs/dates/version ranges
only, no exploit text or reproduction) was retrieved successfully and retained
in advisory-metadata.json. Published metadata includes a range covering 3.0.17;
this pinned reference is not recommended for deployment. No Rust dependency
admission changes; existing Cargo.lock hash recorded. Cargo audit/deny not run
(optional). No broader syntax, unknown operators, filters, corpus, security or
vulnerability tests, instrumentation, or GitHub writes.
