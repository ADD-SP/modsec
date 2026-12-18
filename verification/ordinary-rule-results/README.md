# Ordinary condition-result observation (T-2910)

Bounded design: render the public native result wording from the already-computed
leaf boolean at its completion boundary, before actions, for ordinary non-chain,
non-multiMatch pass/SetVar/skipAfter predicates. The shared writer preserves
level gates, host callback unwind containment and typed file errors. No operator
replay, test ID/fixture checks, adapter-generated text or oracle instrumentation.

Base: 72a6711b58d7353cdafdbf7d7ab3dac61b101c69. #1396 is included;
#1406's ordinary server text is separate. Coordination with its owner confirmed
no intentional overlap with retained match reasons. REG adapter/evaluate files
are unchanged. The existing paired executor is reused, not modified.

Two manually screened ordinary original cases: `operator-UnconditionalMatch.json#1`
(form `param1=value1&param2=value2`) and `operator-validate-byte-range.json#1`
(percent-encoded ordinary Unicode path). Original inputs, rules and expectations
are copied unchanged; supplied client/server addresses are transaction metadata
only, never network destinations. No requests, hooks, includes or external files.

These are *public debug facts*, visible in pristine v3.0.17 logs. Matching their
original predicates is meaningful; it is not a claim that unrelated internal
assertions, all diagnostic wording, or complete §5.3 results agree. Both streams
and predicates are retained. Other official records remain explicitly held.
§2.2 NOT met; the gap remains open pending independent confirmation.

Reproduce in the pinned Appendix A image (offline inherited Cargo configuration):

```sh
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --execute-file operator-UnconditionalMatch.json \
  --execute-file operator-validate-byte-range.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/t2910-pairs
CARGO_NET_OFFLINE=true cargo test -p modsec --test message_logging host_debug --locked
CARGO_NET_OFFLINE=true cargo test -p modsec --test message_logging debug_log_level --locked
```

New output directory required. Baseline paired exit 1 (both Rust debug assertions
fail); repaired paired exit 0 (both pass on both engines). These verdicts concern
original assertions and bounded result facts, not complete logging compatibility.

§6.2: no dependency or lock changes, so no new direct/transitive versions.
§6.4: safe formatting and existing safe observer/file writer only; no changed
unsafe declarations/contracts, FFI arguments, lifetimes or operator dispatch.
Existing regex/validation FFI paths still execute once with identical arguments;
the new event consumes only their existing boolean. Independent safety scope
assessment is requested, not replaced by author tests. Final acceptance coverage
thresholds are not claimed by this focused delivery.

See [checks.md](checks.md) for separately scoped command outcomes, clean-build
cache recovery, artifact IDs, synthetic phase variants and a failing control.
`before/` and `after/` retain complete selected records; their manifests describe
the full inventory, including held cases which are not claimed as verified.
