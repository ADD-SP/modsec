# Bounded pinned local HTTP host

`pinned_host.py` implements `ordinary-local-http-host/1`. It is an executable,
versioned **local** contract, not a recovered go-ftw/server/backend contract.
Unlike provenance-only bindings (#1367/T-2828), it materializes effective ordered
headers, body framing, response representation and HEAD suppression, retains
exact modeled HTTP bytes, and dispatches those effective API inputs to both
clients. No source-reader or provenance adapter file is changed.

## Contract and boundary

Inputs are the complete explicit records described in `EXPLICIT_EXECUTION.md`.
There are no additional absent-field defaults at this boundary: use the existing
`local_profile.py` when deliberately selecting its declared local defaults.
The host accepts only HTTP/1.0 or HTTP/1.1, GET/HEAD/POST/OPTIONS, `/`, `/get`, `/post`,
`/index.html`, and its fixed ordinary body vocabulary. It requires loopback
`127.0.0.1:12345 -> 127.0.0.1:80`. It never opens a socket.

Source-present headers remain ordered, byte-exact, including ordinary duplicate
non-framing headers. Missing `Host: localhost` then `Content-Length: <byte length>`
are appended. Present Host/length are validated, never overwritten; ambiguous
framing, controls and malformed/non-ASCII fields hold the complete batch. Body
bytes are not URL/form-encoded and no newline is added. The declared response
must be status 200, `text/plain`, `local ordinary response\n`. Its representation
length is 24; HEAD removes response body bytes but keeps that length. `/reflect`
is explicitly unsupported, not simulated. Modeled HTTP bytes are retained for
inspection; they are **not** sent through a server or an HTTP parser. Both
public-API clients receive the corresponding effective headers/body.

The existing backend's lifecycle is unchanged: one ruleset per client, ordered
distinct transactions, all six phases even following an intervention, native
intervention retrieval after each phase. This is a diagnostic local connector,
not nginx/Apache's stop/feedback policy. No test marker is invented. Source
identity and execution ordinal join actual backend transaction tokens, phase
results and raw channels. Error/audit sinks, marker semantics, durable stores,
omitted original transactions, reflect and upstream defaults remain HELD. Raw
stdout/stderr, callbacks and retained messages are not promoted to those sinks.

## Reproduce offline

From a fixed checkout in the supplied image:

```sh
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/explicit-native
python3 -m unittest discover -s verification/crs_offline -p test_pinned_host.py -v
# Requires the existing hash-locked pure ruamel.yaml installation, no new package.
PYTHONPATH=verification/crs_offline /opt/venv/bin/python \
  verification/crs-source-reader/local_profile.py \
  /opt/owasp-crs-4.31.0/tests/regression/tests /tmp/ordinary-declarations
python3 verification/crs_offline/pinned_host.py \
  /tmp/ordinary-declarations/records.json /tmp/pinned-host-results \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

Use fresh output paths. Preserve `/tmp/ordinary-declarations` too: it retains the
entire original inventory, unchanged original assertions and every held stage.
The host batch is atomic: one unsupported record prevents **all** dispatch, not
a silent omission. Malformed/duplicate-key JSON is archived before rejection.
`declared-records.json` is byte-exact. `effective-records.json` and
`host-report.json` record the contract, original/effective input, inserted headers,
modeled request/response bytes (base64/hash/length), implementation hash and
ordered association. The nested execution report retains exact source SHA,
client binaries/sources, effective configuration/include order/source snapshots,
Rust loader receipts, MEX1 input, versions and raw process channels. Native read
receipts remain held. No official input or assertion is edited or inferred.
`observed` means complete bound phase traces, **not** successful behavior,
official assertion coverage, server status agreement or engine compatibility.

## Checks and safety

Eleven methods cover exact GET wire bytes, POST body/ordered duplicates, HEAD,
expectation independence, normal/boundary/framing/connection rejection, atomic
ordering and duplicate identities, malformed input archival, actual full-CRS
GET/HEAD/POST transaction association and failed producers. Existing backend and
source-reader regressions remain applicable. No new dependency, lockfile,
production Rust, unsafe or FFI contract. Python stdlib only. Existing backend
indirect detector, regex/PCRE2, Geo (not configured here) and native client
lifecycle paths retain the inventory in `CRS-HOST-MATERIALIZATION-001.md`;
functional checks do not substitute for independently scoped Safety findings.

The authoritative upstream harness is still unavailable locally. Installed CRS
metadata pins `ftw==1.3.0` in legacy requirements and container digests in
`tests/docker-compose.yml`, but those files do not implement serialization,
backend responses, server sinks or matching semantics. No external dependency
or service was fetched, no traffic sent and no instrumentation added. This slice
makes the explicitly local ordinary experiment reproducible; it does not close
either host-materialization or original-predicate gap, or satisfy §2.2.
