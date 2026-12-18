# Inert CRS source reader

This standalone verification tool indexes original YAML as data only. It does
not import the older transaction adapters, run FTW hooks, construct requests,
open sockets, infer server defaults, evaluate predicates, or claim compatibility.
Every transaction and compatibility result remains **held**.

## Reproduce

Use Python 3.13+ and the hash-locked verification-only dependency:

```sh
python3 -m pip install --no-deps --require-hashes -r verification/crs-source-reader/requirements.lock
cd verification/crs-source-reader
python3 -m unittest -v
python3 check.py /opt/owasp-crs-4.31.0/tests/regression/tests /tmp/crs-source-evidence
# Optional single JSON inventory (uses more memory):
python3 reader.py /opt/owasp-crs-4.31.0/tests/regression/tests > /tmp/inventory.json
```

For offline reproduction add `--no-index --find-links=DIR` to pip, using the
archived wheel below. `check.py` writes a compressed JSONL record per source,
summary, parser metadata, command, environment and exact Git head. Preserve the
output together with the test log. No upstream harness is retrieved or run.

## Representation and scope

`ingest(raw, source)` returns a JSON-safe record. Original bytes are retained as
base64 and SHA-256 even when parsing fails. Node spans are half-open UTF-8 byte
ranges with one-based line/column marks; Unicode and CRLF are tested. The full
ordered node tree retains keys, unknown metadata, scalar YAML tags, scalar
lexical values and styles. Scalar `value` is decoded YAML Unicode, **not** a
constructed Python value or a synthesized HTTP wire representation. Binary tags
are retained without constructing or decoding a request body. Raw source spans
remain available for exact spelling and encoded bytes.

Test identity is `(relative path, source SHA-256, test ordinal)`; stage identity
adds the stage ordinal. Declared rule/test identifiers are separately retained
as typed nodes. Stage input must be a mapping. Absent, explicit-null, empty and
nonempty output expectations stay distinct. No request/expectation fields are
filled, normalized, reordered or executed. Output predicates are inert nodes.
There is no schema validation of request methods, ports or predicate semantics.

Only single-document UTF-8 YAML 1.2, string mapping keys and scalar string/integer
identifiers are indexed. YAML 1.1 directives, aliases/anchors, merge keys,
duplicate keys/declared test IDs, custom tags, nonmapping inputs, wrong structural
types and missing required identity/structure fields fail closed per source.
Explicit tags are retained, not constructed or semantically validated. Limits:
4 MiB per source, 100000 parser events, depth 80. A failed source retains its
bytes and reason, with no partial test list presented as complete. Enumeration
retains read errors and refuses symlink files. An empty/comment-only document
is held, not counted as an executed or passing test. Directory names and file
names are never interpreted as rules or requests.

## Parser/dependency decision and safety inventory

The local Rust cache contains no YAML parser (yaml-rust2, saphyr or serde_yaml).
Adding a Rust binding to a native parser would introduce unnecessary FFI for
this inert tool. CPAN YAML was already found lossy in T-2751; it is not used.
The old PyYAML adapter is not imported, installed or re-evaluated here.

Selected mature alternative: **ruamel.yaml 0.18.6**, pure-Python event parser
and composer, explicitly `YAML(typ='safe', pure=True)`, never a constructor.
Its wheel metadata records release/update date **2024-02-07**, well over 336
hours before this work (2026-12-18). Source: standard PyPI wheel, MIT license;
SHA-256 is pinned in `requirements.lock`. The wheel's metadata and exact bytes
are archived. For Python 3.13+ there are no applicable runtime dependencies;
`ruamel.yaml.clib` is conditional on CPython <3.13, and documentation/Jinja
extras are not selected. The reader rejects older Python versions. An initial
attempt to provision an old optional native wheel failed; the final pure-only
installation succeeded. `provision.log` retains both attempts.

No new/modified Rust, unsafe blocks, unsafe functions, unsafe impls, or FFI.
No existing engine/FFI code or dependency graph is affected. No native YAML
extension is installed or used in the clean check. Pure Python uses the image's
existing CPython runtime; no new native safety objects are introduced. Local
metadata, license and source/hash review were performed; no network advisory
query or vulnerability scanner was run, so no claim of an exhaustive advisory
check is made. Third-party parser behavior is bounded by source/event/depth
limits and failure-closed records, not asserted to be a safety proof.

## Evidence and limitations

At implementation checkpoint `68b2631a18d5c6d851459036a2d8158a932ec5d4`, a
clean unpreheated container installed only the locked wheel offline, compiled
Python, passed seven test methods, and parsed the local original CRS source
files without execution: **336 files, 335 ingested, 5328 tests, 5334 stages**.
`REQUEST-920-PROTOCOL-ENFORCEMENT/920539.yaml` was held as an empty/comment-only
YAML document, SHA-256
`8cc0231478fb022b720dfb16ba6dcfde7d9381d86b560c897fa552f877b6a965`.
All 5334 stage executions remain held. CRS revision provenance is the offline
image's declared `af4996c059bb1bdfc269f685b5c816d33027f242`; the extracted source
has no Git metadata, so each consumed file hash is recorded independently.

Artifacts:

- Wheel: `fad29dfe-a5bf-4012-8600-22f89274745e`.
- Exact original source bytes and parsed nodes: `23d23181-dfee-4d6a-8cc7-599384d9774a`.
- Clean logs/environment/hash index/metadata: `9df9a384-aadc-4701-841f-1582ae0c4717`.

Additional tests cover dependency/size guards and CLI archive known answers.
The final PR records their current-head evidence. No engine changes: workspace
Cargo tests, §2.1 engine example, Rust formatting and Clippy are not applicable
to this Python-only change. Existing replay tools remain unchanged and their
transaction execution is outside this assignment. Full official-test execution,
assertion results, wire encoding policy and behavioral comparison remain held.
