# Native F response protocol selection

- **Category:** bounded serializer semantic difference.
- **Status:** implementation and permanent controls present; paired exact-head evidence pending from assigned Designer.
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

Public reference source/runtime available locally reports ModSecurity `3.0.17`; `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. The public comparison details above are the reported Native observations from comment #7799117345, not a new Native execution by this author. The assigned participating Designer has been asked for the paired BEFORE/AFTER source-built Native comparison at production checkpoint `c70f137426fa2f9893149a27ea742fc6a2ef5ca2`; that evidence is not yet included. This report does not claim that a C++/Rust identical-input pair has been independently executed here.

Rust check command on the implementation plus regression revision `518e69bacc85aa71c5254241c2a8409867b15e27`:

```sh
cargo test -p modsec --test audit_text --locked
```

The relevant target passed all 16 tests. The exact output assertions are preserved in source as the durable raw-byte expected observations. Rust tool versions at the local reproduction: rustc 1.100.1, Cargo 1.100.1; installed reference pkg-config reports 3.0.17; GCC 14.2.0. No full process environment was captured. No files/sinks, audit emission, interventions, live scenarios, external traffic, identities, or real policies were used in the Rust regression.

## Design and limits

Native-compatible F uses the request protocol bytes already supplied by the host, while retaining known response status and response headers. It does not mutate or derive any host response field. The new selector is opt-in, so callers relying on historical response-protocol rendering continue to have that API. Native `serialize_audit_serial` remains unchanged. This evidence is limited to ordinary synthetic fruit-label cases and the described F start line; it is not a claim of complete Native audit compatibility.
