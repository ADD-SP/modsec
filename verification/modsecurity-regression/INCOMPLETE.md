# Bounded incomplete-execution follow-up

Use `--benign-incomplete` for the fixed, manually inspected 16-case local subset
of the 36 T2843 incomplete Rust records. It is exclusive with other selection
options. The entire installed inventory and local resources are checked against
the pinned release archive; original rules, requests and assertions are unchanged.
This is not permission to execute arbitrary inventories or the other cases.

```sh
cargo build -p modsec-reference-regression-replay --locked --offline
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression --benign-incomplete \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-followup
```

Expect exit 1 for observed assertion failures or incomplete executions, 2 for
harness faults. No external-resource substitution or access is permitted. The
four remote originals remain held. Other unselected records are explicitly held,
not successful executions. The confined clients cannot create network sockets;
no script/hook, malformed-body, regex-limit or adversarial original is admitted by
this selection. Built-in synthetic cookie labels are fixture data, not credentials.

## Error and observation contract

- `load_rejection_observed`: real loader rejection; transaction phases did not run.
- `typed_engine_error_observed`: a phase returned a public `TransactionError`.
  Variant identity is obtained by Rust enum matching, not parsing `Display`.
  Debug-framed nested causes and the original diagnostic are retained.
- `host_attachment_error_observed`: a host attachment failed before phase entry;
  it is not evidence that the phase itself ran or that the engine denied a rule.
- `untyped_error_recorded`: legacy error evidence has no trustworthy typed cause.
- `unobserved`: no recognized execution result. Never replace this with acceptance.

The `completed`, `attempted` and `skipped` fields remain distinct. A real error
return is an observation, **not** a successful transaction, load rejection or
fabricated HTTP denial. Later phases remain unobserved; original terminal status
and complete-stream predicates remain held on this path. The aggregate coverage
stays `incomplete_execution`, with a separate precise termination classification.

The jail now supplies the actual named UTC TZif file used by `TZ=UTC`, identically
on both sides, recording its hash. Missing that file caused the eight TIME-family
errors in the previous confinement, not a demonstrated production clock defect.
A positive/negative control tests present and deliberately absent timezone data.

Full mode additionally compares retained message snapshots (ordered rule IDs,
severity, version, revision, accuracy and maturity) at each reached phase. An empty
snapshot is observed; an absent snapshot is held. Message text/tags are compared
separately. These fields do not establish complete log fidelity. Rust TX assignment
and structured host deliveries remain raw evidence without an equivalent native
collection/renderer contract. Audit availability and serializer errors are retained;
missing audit streams never compare equal. Audit raw equality is informational,
not semantic compatibility. Persistent collections, expiration, capture provenance,
server rendering and audit normalization remain open.

See [the measured report](evidence/T2856/REPORT.md) and its per-case index. No
§2.2 transition, complete-suite run, Gap closure or full compatibility is claimed.
