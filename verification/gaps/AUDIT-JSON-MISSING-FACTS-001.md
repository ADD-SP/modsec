# AUDIT-JSON-MISSING-FACTS-001

- Category: semantic difference
- Status: open (bounded fix; independent integrated closure outstanding)
- Scope: configured JSON Serial/Concurrent audit, absent connection or response headers
- Discovery revision: 2c9d05ee4215b1c9bcaa5d5fa764843924c5e774
- Reproduction revision: e004aee19701ef9de863d23c588474fc4e8ffa43
- Task: T-2916; discovery T-2904
- Paired BEFORE/AFTER artifact: 98ba5f30-dff5-46d1-b776-43675961985d
- Paired artifact SHA256: 544ec3cb02116620baa77b626f77d9db275898b283e966e265aca9a3e3c61e3e
- Tested integrated repair revision: 01f959279d1ed19ab00cfb48018efb1cc5318ac2
- Independent closure: outstanding
- Parent: GAP-0110-audit-log-parts.md
- Related, distinct root cause: REG-ACTUAL-AUDIT-LOGGING-004 (unavailable denied Native records)
- Discovery artifact: 3408d94b-413d-44bc-bbe5-b8785f60fa96
- Artifact SHA256: 9a94c138011507fe53ab92355100a470d21363b486fb4d5106ce5a73e8b86731

## Counterexample and actual behavior

T-2904 retained 12 groups/72 transactions per engine. On selected transactions,
native logs four JSON records per group despite missing processConnection or no
response-header additions. Rust logs none and returns typed
Serialization(IncompleteConnectionFacts) or Serialization(MissingSectionFacts(F)).
Unselected logging completes; complete-fact controls match. This is not a control
selection difference and not the distinct unavailable-denied-record root cause.

Fresh participating-author reproduction in `verification/audit-missing-facts/`
uses fresh willow rules/inputs, 54 groups/324 transactions per engine, both writers,
implicit/ABCFHZ/ABIJDEFHZ, initially Off/On/RelevantOnly. BEFORE 18 complete groups
match; all 36 missing-fact groups differ. Native has empty IP strings/zero ports
when connection processing is omitted, and empty F headers when none were added.
The source, commands, exact rules/schedules, selection and normalization contract
are documented there; paired evidence is retained separately by immutable artifact.

## Root cause and bounded repair

Configured writers reused a strict explicit host-context serializer. That API
requires connection/F facts instead of native's constructor-initial values. An
internal configured-only JSON projection now uses empty addresses/zero ports for
each absent connection member, and empty selected F headers for an absent slice.
Present data is not replaced. Explicit serializer contracts, malformed present
fact errors, other missing mandatory facts, and failed-write sticky errors remain.
Native framing, eligibility and transaction state are unchanged. No new dependencies,
FFI, unsafe or filesystem authorization changes. Partial individual connection
members are covered as Rust API boundaries, not claimed native API counterparts.

AFTER participating-author comparison: all 54 complete normalized ordered JSON
record groups match, including selection and duplicate member order. This is
bounded evidence, not full audit parity or independent closure.

Permanent regressions: shared `audit_harness::missing_facts` tests exercise
Serial/Concurrent, four part selections including AZ with unselected F, all three
initial audit modes, complete/absent/partial connection members, absent F, combined
missing connection+F, exactly-once logging, strict public API errors and malformed
present facts with sticky typed failure and zero output. Existing Native and JSON
strict API regressions are retained. Gap stays open for independent integrated
confirmation; §2.2 transition has not been met.

## Extension: omitted response status and server name (T-3282)

The initial record omitted connection processing and response facts but still
contained a phase-1 rule message. On integrated 826e016, Rust configured JSON
logging failed with `Serialization(MissingSectionFacts(A))` and produced no
record. The native T-3255 client had supplied a Host header and response headers,
so it did not isolate this omission. A public-API C++ v3.0.17 client was therefore
run with the same Serial JSON configuration and rule, calling connection,
URI, request headers/body, and logging only: it deliberately omitted Host,
response headers, and all response status/protocol calls. Native logging succeeded
and serialized its constructor/current values (hostname from server IP,
http_code 200, empty response body and headers) plus the rule message.

Native implementation evidence: `src/audit_log/writer/serial.cc` calls
`Transaction::toJSON(parts)`; `src/transaction.cc:1567` emits transaction values
without checking these optional host facts. Evidence artifacts: native minimal
client `b8fd1a52-4506-44be-8a3e-11c2dd18e21d`, rules
`77da5c5c-fe39-46c3-b50d-3dcc6058fc9b`, output
`f724e26a-c142-4aba-83b0-10c830eca35a`; prior Rust raw evidence
`0186c7a7-b804-4c83-8563-b19f2ecd9841`.

Configured JSON now applies the same transaction initial values only where
facts are absent: request protocol empty, hostname from server address, response
status 200, and empty selected response-header collection. Supplied values are
retained; explicit in-memory serialization remains strict. The regression
`configured_json_uses_native_initial_response_facts_when_host_omits_them` covers
a serial POST deny and asserts the emitted record fields/message. This extends the
existing bounded repair; independent integrated confirmation remains outstanding.

Follow-up T-3282 verification explicitly removed the facts from the earlier
T-3255 native client's sequence (the earlier client did supply Host and
`processResponseHeaders(200, "HTTP/1.1")`, as its source/report record). In
v3.0.17, compiling the minimally modified client with `g++ -std=c++17` and
`pkg-config --cflags --libs modsecurity`, then running it against the same local
rules, still wrote both Serial JSON records. The POST record contained the
synthetic deny message, `is_interrupted:false`, `request.hostname:"127.0.0.1"`,
`response.http_code:200`, and empty response body/headers; GET had no messages.
It supplied neither Host nor response headers/status/protocol. The client and
raw output are artifacts `faef79a3-faae-4a93-bccc-058cfc30dfba` and
`75e439ba-e582-49be-9982-c71f41f7c0ec`. Native source inspected in
`/opt/modsecurity-3.0.17/src/transaction.cc` (`Transaction::toJSON`, part A and
following fields): it emits transaction members directly from current state,
not conditionally on response callbacks. On the updated Rust head, the specific
regression above passes and its configured JSON path uses the same initial
values only for absent facts. A client providing response status/protocol,
Host/server name and response headers continues to serialize its supplied
values (covered by the configured missing-facts matrix's complete-facts cases).
