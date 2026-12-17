# Native F response protocol selection

- **Category:** bounded serializer semantic difference.
- **Status:** implemented; paired BEFORE/AFTER evidence retained. Awaiting independent review of the updated PR.
- **Scope:** in-memory `serialize_audit_text_native` F start-line protocol only. The legacy `serialize_audit_text`, `serialize_audit_serial`, response fields, B projection, headers, selection and routing are unchanged.
- **Affected §6.4 objects:** none identified. This increment changes tests and documentation only; production implementation is the previously reviewed safe Rust path, without FFI or `unsafe`.

## Public counterexample and raw observations

Read the complete public discussion on PR #1072 (comment #7799117345) before making this regression. It explicitly records the protocol-only counterexample with otherwise supplied facts: request protocol `HTTP/1.0`, response protocol `HTTP/1.1`, status `202`; Native F start line `HTTP/1.0 202`, Rust legacy projection `HTTP/1.1 202`. Its second control explicitly supplies an empty response protocol and request protocol `HTTP/1.1`; Native emits `HTTP/1.1 202`, while the Rust legacy projection emits ` 202`. The source reports these as two protocol-only differences, separate from the unrelated ordering comparison. This regression addresses the Native behavior through a separate API and deliberately preserves the legacy result.

The permanent Rust regression is `native_f_protocol_tracks_request_protocol_without_erasing_empty_or_missing_facts` in `crates/modsec/tests/audit_text.rs`. It asserts full output bytes, including the A/F/Z frame, for the public swapped-protocol case; it also covers equal protocols, explicit empty response protocol, explicit empty response headers, missing request protocol (typed `MissingSectionFacts(F)`), repeated response-header order, F-only, BF, and full Serial/legacy controls. Its exact expected key lines are:

```text
Native API, request HTTP/1.0 / response HTTP/1.1 / status 202: HTTP/1.0 202
legacy API on the same transaction:                         HTTP/1.1 202
Native API, request HTTP/1.1 / response protocol explicitly empty: HTTP/1.1 202
legacy API on that transaction:                              [space] 202
```

No missing status or protocol is fabricated. The explicit empty response protocol is `Some(&[])`, not `None`; missing request protocol remains a distinct typed error. The explicit empty response-header slice is separately exercised.

## Reproduction and evidence boundary

Public reference source/runtime reports ModSecurity `3.0.17`; `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Full source-only evidence (C++ and Rust source clients, shared rule files and TSV inputs, raw output, normalized comparisons, commands, and allowlisted versions) is retained under `verification/gaps/AUDIT-F-PROTOCOL-001/designer-evidence/`, restored from bundle `7be9707b-d677-439b-9cde-734174c86c6a` (SHA-256 `958d973e49840136814a537b7fdbab3d54755abe894f2b16e7c4bc252f47f927`). Its `SHA256SUMS-combined` and `SHA256SUMS-current` manifests passed. BEFORE and AFTER inputs are identical bytes, but the participating Designer explicitly discloses that physical/inode continuity across the turn boundary was lost; retained BEFORE Native observations were not rerun.

**Endpoints and paired observations:** BEFORE Rust endpoint is the actual task fork `42f2c8a8056f3a69dced3375b68fd8c13b395bfe`, paired with installed unmodified Native v3.0.17 on the same physical rule files and inputs. Requested AFTER Rust endpoint `c70f137426fa2f9893149a27ea742fc6a2ef5ca2` was freshly built in a detached clone; its Native-text public API client was compiled and run against the shared restored input bytes and retained Native observations. Across 8 ordered synthetic transactions x `FZ`, `BFZ`, `ABFZ`, the new API matched Native B/F payloads and ordered messages 24/24; known message assertions passed 24/24, selected B matched 16/16. Both cited counterexamples match: `public-10` → `HTTP/1.0 202`; `public-empty` → `HTTP/1.1 202`. Equal 1.0/1.1, swapped protocols, explicit zero headers, negative HEAD/204, and fresh-positive controls were included. Existing Serial remains unchanged: 9/24 comparisons match and the same 15 protocol-only differences remain; ordered message assertions pass 24/24. The new Text API is not a full Native Serial record; `ABFZ` is a control selection, not whole-envelope parity.

The retained evidence includes request/response header TSVs, explicit empty-header control, shared Native-format rules, transaction TSV, Rust/C++ public API clients, raw ordered hex records, diagnostics, normalized B/F payloads, comparisons and source/build versions. The Native client avoids `processLogging` and audit sinks while using the public Native record formatter; Rust calls `process_logging` only to finalize its in-memory serializer. No audit output or intervention was used. All values are finite synthetic fruit labels. These are participating Designer measurements, not independent verification.

Rust check command on the implementation plus regression revision `518e69bacc85aa71c5254241c2a8409867b15e27`:

```sh
cargo test -p modsec --test audit_text --locked
```

The relevant target passed all 16 tests. The exact output assertions are preserved in source as the durable raw-byte expected observations. Rust tool versions at the local reproduction: rustc 1.100.1, Cargo 1.100.1; installed reference pkg-config reports 3.0.17; GCC 14.2.0. No full process environment was captured. No files/sinks, audit emission, interventions, live scenarios, external traffic, identities, or real policies were used in the Rust regression.

Other author checks, reported separately on implementation/test head `518e69bacc85aa71c5254241c2a8409867b15e27` and documentation/evidence head `b9386629fd2212b03f89821e3dff2af2501469ec` (no production changes after the test commit):

| Command | Scope | Result |
|---|---|---|
| `cargo test --workspace --locked` | Entire workspace and doctests | Passed; exit 0 |
| `RUSTFLAGS='-D warnings' cargo build --workspace --locked` | Entire workspace | Passed; exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Entire workspace, all targets | Passed; exit 0 |
| `cargo +nightly fmt --all -- --check` | Workspace formatting | Passed; exit 0 |

These are author-run checks, not independent review. The paired Designer comparison used its own separate exact checkpoint and did not run these product checks.

## Design and limits

Native-compatible F uses the request protocol bytes already supplied by the host, while retaining known response status and response headers. It does not mutate or derive any host response field. The new selector is opt-in, so callers relying on historical response-protocol rendering continue to have that API. Native `serialize_audit_serial` remains unchanged. This evidence is limited to ordinary synthetic fruit-label cases and the described F start line; it is not a claim of complete Native audit compatibility.
