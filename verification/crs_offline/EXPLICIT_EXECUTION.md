# Explicit offline execution backend

This is a working paired public-API backend, **not a CRS suite runner**. It
loads `fixed-startup-profile.conf` unchanged: the real CRS 4.31.0 setup example,
all 27 ordered rule files and their data references. Both implementations read
that same profile. No official input, rule, or expectation is changed. There is
no socket, upstream HTTP service, `/reflect` implementation, reference simulation,
or instrumentation. It is separate from YAML ingestion and synthetic load-only
controls. `explicit_execution.execute` is usable by an ingestion caller after
that caller has provided every host input explicitly.

## Reproduce

From the repository root in the authorized offline image:

```sh
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/explicit-native
python3 -m unittest discover -s verification/crs_offline -p test_explicit_execution.py -v
python3 verification/crs_offline/explicit_execution.py \
  verification/crs_offline/fixtures/explicit-execution/ordinary.json \
  /tmp/explicit-results --rust target/debug/modsec-explicit-execution \
  --native /tmp/explicit-native
cargo test --locked -p modsec-unit-replay
cargo +nightly fmt --all -- --check
cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings
```

Use a fresh output path. Preserve inherited Cargo settings; do not clean the
shared target directory. The JSON report stores the source SHA, exact input and
transport, public-client source/binary hashes, command argv, allowlisted tool
versions, profile/rule/data identities before and after execution, raw stdout
and stderr (also separate files), errors and return codes. It does not collect
an environment dump, credentials, registry configuration, or cache endpoints.
The native runtime version is in its raw `VERSION` record. Public Rust loader
read receipts are validated against file bytes; native read receipts remain
explicitly held because that public loader does not expose them. Snapshots alone
are not claimed as native read receipts.

## Explicit input and host policy

`ordinary.json` is an ordinary **synthetic** GET `/example`, with an explicitly
supplied local response. It is not an adaptation of an upstream response.
Each list entry has nonempty `identity`, `input`, and optional `expectations`.
Identity may contain source path/hash, test/stage ordinals, or caller labels;
the original JSON bytes and source ordinal always remain available. Expectations
are retained but not evaluated. All input keys are mandatory:

- Lowercase hex byte fields: `method`, `uri`, `protocol`, `remote_addr`,
  `remote_port`, `server_addr`, `server_port`, `body`, `response_protocol`,
  `response_body`.
- `headers`, `response_headers`: ordered lists of `[name_hex, value_hex]`,
  preserving duplicate names, empty values, and non-UTF-8/NUL octets.
- `response_status`: explicit integer 100–599, not an intervention projection.

Missing response fields, unknown fields (including raw HTTP/reflect instructions),
invalid hex, NUL in native C-string arguments, non-loopback connection metadata,
or unrepresentable protocol/port values hold that record with its reason. No
request/body/response defaults are invented. Protocol tokens must be explicit
`HTTP/<numeric>.<numeric>`; only the request token's `HTTP/` prefix is removed for
native `processURI`, whose API supplies the prefix itself. Neither client sends
network traffic. JSON syntax/duplicate keys invalidate the document with an
error; the exact document is written before parsing. There is no silent filter.

Valid records run in order against one reused ruleset per client, with distinct
transactions. A held record is not executed and has a source-to-execution ordinal
mapping; therefore any intended persistence across an omitted transaction is
**held**, not verified. Host policy calls connection, request headers, request
body (even empty), response headers, response body (even empty), and logging
exactly once. The response is supplied at its real host boundary, never inferred
or rewritten using an intervention. Earlier errors/interventions do not cause
this explicit host to skip later calls; every rejection is retained. Rust body
submission and native append results are separate from phase results.

## Observation and limits

`TX`/`END` bind execution ordinal to the implementation's transaction token;
`PHASE` preserves actual returns/errors and native intervention fields (status,
pause, disruptive, URL, log). The native intervention getter is called after
each phase and can consume pending intervention state. This is an explicit
connector policy, not a claim about a particular server connector. Rust phase
results retain the public outcome including deny/redirect/error details.
`MESSAGE` snapshots preserve ordered occurrence, transaction, rule and phase;
Rust contexts include source origin and native raw log records include source
information. `MESSAGE_BYTES` retains Rust's indexed public message/logdata/tag
byte projections with absent versus present-empty distinctions. `CALLBACK` is a
separate channel, not reconstructed from retained messages. Rust's final
`RETAINED` view is also separate: entries outside its legacy message/context view
lack public per-entry phase association and remain held for that association.
No normalization or equality judgment is performed. Native formatted log bytes
are not equated to Rust Debug projections. Audit sink output, complete variable
readback, persistent-collection equivalence, host feedback, raw HTTP parsing and
upstream behavior remain held. Rust preattaches URI and headers at transaction
construction whereas native supplies them after connection; any observability
of that timing difference is held, not assumed equivalent.

`dispatch: observed` means both clients emitted the complete bound phase trace,
not that phases succeeded or behavior/expectations matched. Return errors remain
raw evidence. Incomplete execution, launch errors/timeouts, or changed sources
produce held dispatch. Compatibility and expectation results are always held.
This work neither runs the official CRS suite nor satisfies stage-switch §2.2.
An original request without a fully specified response is held; the synthetic
response here must never be substituted for an absent upstream response.

## Tests, dependencies, unsafe inventory

Nine substantive tests cover exact binary/duplicate-header transport, malformed
and absent values, partial/duplicate/misassociated observations, GET/POST/GET
known-answer 403 isolation, phases 2–5 logging/body controls, the actual complete
CRS graph on an ordinary request, explicit held records, failed launches,
load-error preservation and truncated client input. The synthetic rule profile
is separate from the full-CRS profile and never substitutes for it.

No dependency or lockfile change; no production engine change; no Rust `unsafe`
or unsafe impl is added or modified. The new Rust binary exercises existing
safe public loading, transaction, observer and body APIs, indirectly reaching
`modsec::detector::{detect_sqli,detect_xss}` C calls and the existing PCRE2 wrapper
when the full CRS executes. Their contracts are unchanged. Native client lifetime
inventory: engine/rules outlive each transaction; callback `RuleMessage` borrowed
only synchronously; strings/headers/bodies remain alive through the API calls;
`ModSecurityIntervention` is initialized and its API-owned URL/log buffers freed
exactly once with the official helper after each observation. The reference
library is verification-only; production Rust does not link it. Dedicated Safety
routing is requested through the Driver for these indirect paths before merge;
ordinary tests do not replace a Safety conclusion.

## Optional pinned local ordinary host

`PINNED_HOST.md` documents the opt-in `ordinary-local-http-host/1` executor.
It provides deterministic local header framing and HEAD response handling before
this backend, with exact modeled wire bytes and effective-input receipts. It is
not upstream go-ftw/server materialization; original assertions, reflect,
complete sinks and official defaults stay held. Existing explicit execution is
unchanged and never applies that contract implicitly.
