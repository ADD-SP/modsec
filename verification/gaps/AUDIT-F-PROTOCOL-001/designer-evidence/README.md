# T-2229 participating Designer BEFORE evidence

Author-side measurements by agent-5269, not independent verification. Production fork and measured Rust endpoint: `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` (actual get_task.workspace.base). Product checkout untouched. A new disposable local shared source clone was checked out detached at that exact endpoint before adding a temporary public-API example. No production edits, tests, commits, safety work, instrumentation, intervention calls, network requests, corpus, audit sinks, or file emission were used. Consumers are compiled from included source, not archived tools. Installed `/usr/local` unmodified reference reports ModSecurity v3.0.17 via runtime and pkg-config; official archive hash matches Appendix A.

## Inputs and observables

Both clients open the identical physical `inputs/{FZ,BFZ,ABFZ}.conf` and `inputs/transactions.tsv` files. Columns: transaction label, method, URI, bare request version, explicit response protocol (empty TSV field means supplied empty), status, header set (`empty` explicitly supplies zero headers). Equivalent request API encoding: native `processURI(uri, method, bare_version)`; Rust `with_protocol("HTTP/" + bare_version)`. Both receive documentation-only connection facts 192.0.2.1:1234 to 192.0.2.2:80 and the same synthetic transaction ID. Both consumers read the same physical request-headers.tsv and response-headers.tsv files, retaining the exact octets and order; the empty-header TSV control explicitly supplies zero headers. Both read shared rule files without changes.

Transactions reuse a ruleset for each mask and run in TSV order, with fresh transaction state. Request headers are processed first, then response headers/status/protocol are attached and response headers processed. Bodies are absent and neither body phase is called. Native uses public `tx.m_rulesMessages` and `toOldAuditLogFormat(r.m_auditLog->getParts(), "", "")`. No native `processLogging` call is made (to avoid sinks); Rust calls `process_logging` to finalize the in-memory serializer. No phase-5 rules are present; conclusions do not cover native phase-5 processing or emission. Native stderr contains existing public ordinary fruit pass/log diagnostics, preserved separately. Raw stage returns are retained, not interpreted as behavioral parity. Native positive load count 2 and Rust accepted record indicate accepted rules; native's parser diagnostic buffer also contains `Failed to open file: ` despite successful load and actual rule execution, retained as-is, not classified as a rejection.

## Actual findings

8 transactions x 3 configured parts masks = 24 observations per engine. Native always renders F using the supplied request version in these fixtures. BEFORE Rust uses supplied response protocol:

- Public #1072 comment #7799117345 counterexample request1.0/responseHTTP/1.1/202: native `HTTP/1.0 202`, Rust `HTTP/1.1 202`.
- Public counterexample request1.1/response-explicit-empty/202: native `HTTP/1.1 202`, Rust ` 202`.
- Swap request1.1/responseHTTP/1.0/202: native `HTTP/1.1 202`, Rust `HTTP/1.0 202`.
- Equal1.0 and equal1.1 controls match. Known empty request/response header lists retain the first discrepancy. Fresh positive repeats explicit empty discrepancy after HEAD negative.
- 15/24 B/F behavior comparisons differ; 9/24 match. B payloads equal in all 16 selected observations, preserving repeated-header spelling, order, value association and empty values. All F header lines equal; differences are only F status-line protocol.
- Both actually emit ordered public messages `(892901, apricot), (892902, nectarine)` for all seven GET/202 inputs; HEAD/204 emits none. 24/24 known-answer message assertions pass. These assertion results are distinct from the 15 observed compatibility differences.

All 7 public PR1072 discussion items were read in full with next_offset null before fixture construction. The two cited protocol combinations are reproduced with new ordinary labels and rules; this does not rerun the earlier header-order study or original historical 33 configurations.

## Normalization

`compare.py` preserves complete raw rendered bytes as hexadecimal and ordered messages/transaction association. It extracts B and F sections using only the public section markers, strips LF section framing, and compares the remaining exact ASCII payload bytes; spaces, status, method, URI, header spelling/value/order are not normalized. A (timestamp/framing), Z and whole-record parity are not compared. Native timestamp and synthetic context timestamp differ intentionally. ABFZ exercises the complete serial envelope containing selected A/B/F/Z, not all possible audit parts. No other audit part, missing-fact equivalence, unknown status, raw noncanonical request protocol, arbitrary protocol values, body/log rendering, arbitrary header sizes, cross-platform behavior, or broad compatibility claim is made.

An initial header-literal adapter was replaced by shared physical header TSV input before final measurements; both consumers were recompiled and all measurements rerun. Initial native output before attaching matching connection facts was excluded from final comparison and retained in records/initial-unpaired-connection for transparency. Final native sources/output include matching synthetic connection and transaction identity. The Rust input was unchanged. No earlier endpoint's execution is reused.

## Separate check outcomes

- g++ -std=c++17 native public consumer compilation: exit 0.
- cargo build -p modsec --example protocol_pairs --locked at BEFORE: exit 0, dev profile.
- Three native and three Rust consumer runs: all exit 0; actual messages and rendered bytes retained.
- Product regression tests, Clippy, formatting, coverage, workspace build and safety checks: not run by this Designer (author owns product verification).

## Reproduce

Use source checkout of ADD-SP/modsec available as `/workspace`, and extracted evidence at `/tmp/t2229-pairs` (or change that prefix in commands). Commands:

```sh
P=/tmp/t2229-pairs
# Start from a fresh disposable source checkout; do not edit product files.
git clone --shared /workspace "$P/repro-before"
git -C "$P/repro-before" checkout --detach 42f2c8a8056f3a69dced3375b68fd8c13b395bfe
git -C "$P/repro-before" rev-parse HEAD
mkdir -p "$P/repro-before/crates/modsec/examples"
cp "$P/src/rust.rs" "$P/repro-before/crates/modsec/examples/protocol_pairs.rs"
g++ -std=c++17 "$P/src/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$P/native"
cargo build --manifest-path "$P/repro-before/Cargo.toml" -p modsec --example protocol_pairs --locked
for m in FZ BFZ ABFZ; do
 "$P/native" "$P/inputs/$m.conf" "$P/inputs/transactions.tsv" "$P/inputs/request-headers.tsv" "$P/inputs/response-headers.tsv" > "$P/records/native-$m.out" 2> "$P/records/native-$m.err"
 "$P/repro-before/target/debug/examples/protocol_pairs" "$P/inputs/$m.conf" "$P/inputs/transactions.tsv" "$P/inputs/request-headers.tsv" "$P/inputs/response-headers.tsv" > "$P/records/before-$m.out" 2> "$P/records/before-$m.err"
done
python3 "$P/compare.py" before
```

Exact inputs and client sources are retained physically under `/tmp/t2229-pairs` for requested AFTER; SHA256SUMS and input-inodes-before.txt bind them. Archive contains source, fixed input and screened raw output only, not product/build directories, binaries, caches, environment dumps or credentials. Environment file is restricted to nonsensitive tool versions, compiler/pkg-config flags, kernel architecture, source endpoint and reference archive hash.
