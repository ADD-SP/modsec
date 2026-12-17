# T-2395 author BEFORE measurement

This is participating Designer/author evidence, **not independent review or acceptance**.
Rust source: clean disposable local checkout at task workspace.base
`6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21` (HEAD and clean status measured).
Reference: unmodified installed public libmodsecurity v3.0.17, verified by
pkg-config and runtime `whoAmI()`. No production libmodsecurity dependency.

## Inputs and method

Preserved physical root: `/tmp/t2395-author-pair.Jq0wJH`.
Both clients read the **same physical** `inputs/cases.tsv`, `.conf` files,
`request.txt` (`apple pear`), `response.txt` (`mango plum`) and `empty.txt`.
No real identities: IDs, documentation-range addresses, URI and messages are
artificial labels. Ordinary local text/plain pass/log rules only, no traffic,
interventions, instrumented source, policy evaluation, or executable bodies.
The chosen private audit destination is a fresh regular file under that root,
one per ruleset. The both case reuses its ruleset for full then attached-empty
transactions in that order. All other cases create a fresh ruleset/transaction.
Cases: ACEZ nonempty/empty/absent; ACZ; AEZ; AZ; ACEZ with both accesses Off,
request Off, response Off; ACEZ both On with 5-byte ProcessPartial; input part
order AECZ. 11 inputs, 12 transactions, not randomized.

Reference phases: processConnection; processURI("/fruit","POST","1.1");
request text/plain header; processRequestHeaders; optional appendRequestBody;
processRequestBody; response text/plain header; processResponseHeaders(200,
"HTTP/1.1"); optional appendResponseBody; processResponseBody; processLogging.
No intervention calls. `tx.m_rulesMessages` read afterwards in stored order.
Rust borrows the same input files with its public Request and transaction API,
runs corresponding five phases in order, reads `tx.messages()`, then calls
`serialize_audit_serial` using synthetic host timestamp and boundary context.
Native records are actual Serial sink bytes, not inferred internal state.

## Observations

All 11 configurations load on both sides. Native load returns 3 rules; Rust
accepts. All 60 native phase/logging receipts are 1, all corresponding Rust
receipts are Ok(Continue). These differing API encodings are recorded rather
than compared as literal numbers. Messages (rule ID, message, order) agree on
all 12 transactions. Full body On produces 239501 fruit-start, 239502
apple-seen, 239504 mango-seen. Access Off suppresses the corresponding body
rule; phase-1 message remains. Empty second transaction has only fruit-start.
Native stderr contains ordinary no-callback server rule logs; it is retained.

**Rust BEFORE does not serialize C/E**: 10 transactions return
UnsupportedSection(C), one AEZ transaction returns UnsupportedSection(E).
These include empty and absent selected bodies: selection itself is unsupported.
There are no Rust C/E bytes to compare or infer. The AZ control succeeds and
is byte-identical after normalization (one of 12 transactions). All 11 other
transactions are unsupported comparisons, NOT compatibility successes.

Native selected nonempty C/E appear in canonical C then E order, even when
configured AECZ. Empty/absent bodies omit sections. Body access Off still emits
host-appended full body bytes. ProcessPartial emits apple and mango prefixes.
No full-body bytes leak into the following attached-empty transaction.
Exact representative framing after A's connection facts:

- ACEZ nonempty: `\n---BOUNDARY---C--\napple pear\n\n---BOUNDARY---E--\nmango plum\n\n\n---BOUNDARY---Z--\n\n`
- ACZ: `\n---BOUNDARY---C--\napple pear\n\n\n---BOUNDARY---Z--\n\n`
- Empty ACEZ / AZ: `\n\n---BOUNDARY---Z--\n\n`

Raw bytes and comparison records are authoritative; the examples above are
escaped display projections, not substitute fixtures.

## Normalization and assertions

`compare.py` normalizes only native boundary and wall timestamp to the explicit
Rust context, retaining all bytes/newlines otherwise. Artificial transaction
IDs remain intact, and split records retain case/index association. Raw native
records retain original boundaries/time; no raw evidence is discarded.
`comparison.json` reports observations independently from assertion results.
`assert_before.py` checks the expected BEFORE unsupported receipts, native
part/body framing, message sequence, all lifecycle receipts, and AZ equality.
It passes but does NOT assert C/E compatibility. Normalized records retain
A/C/E/Z full byte sections. Rust normalized output exists only where output
actually exists. No invented bytes for unsupported calls.

## Build and checks

Commands are in REPRODUCE.sh. Native C++ build succeeds with pkg-config flags.
Rust debug public client builds using inherited Cargo settings, stable compiler,
offline and --locked (after adding only this scratch root package to the copied
source lock). Parsed registry package name/version/source sets are equal:
63 source dependencies, 63 client dependencies. Initial unlocked client lock
was superseded **before executing Rust**; it is excluded from public evidence.
No product tests, Clippy, format, coverage or independent review are claimed;
this source-only scratch client measurement does not edit production or Git.
Optional cargo audit/deny were not run. No dependency changes to product.

## Limits and follow-up

Only these ordinary local fixed fruit configurations were measured. No B/F
combined framing, other parts, MIME exclusions, processors, binary bodies,
limit-Reject behavior, errors, off/unfinalized serializer, real clock semantics,
policy, performance or broad compatibility conclusions. Existing regression
and error-path coverage belongs to the Engineer and independent reviewers.
AFTER must use a clean disposable source checkout at the concrete requested
production checkpoint and the **same preserved physical inputs**, then append
new raw receipts and normalized byte comparisons without overwriting BEFORE.

Reproduction script was actually rerun successfully in a second private root
`/tmp/t2395-author-reproduce.OIClns`: exit 0; again 12 message-equal, one serial-equal,
11 explicit unsupported receipts, all assertions pass. This second execution
used fresh files and clean source; it did not replace the preserved primary inputs.
