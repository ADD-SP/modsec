# T-2406 participating-author paired AFTER

Author-team measurements/design, **not independent verification or approval**.

Verified source before and after execution: `02a403ccc1ffdc8eef145bcfbdc5e789549aa40f`. BEFORE remains `499c38247b7d8630c73548439b1f9694ecc49d76`; retained native v3.0.17 records were NOT rerun. Original BEFORE report, sources, runtime version, exact configuration, raw and normalized outputs remain in this archive. Installed source inspection preceded AFTER. Current Rust serializer and host Request source are retained in rust-source/. No repository modifications or GitHub posts.

## Measurement

Identical physical fixture bytes are reused from BEFORE (sha256sum -c fixtures.sha256 passes). Both clients read cases.tsv and the exact AZ.conf/ACEZ.conf files. Rust accepts both full configs. Native reference path is harmless stored configuration on Rust; Rust never opens it. Both clients execute request headers, optional body attachment, request body, response headers, optional response body attachment, response body and logging in that order. Rust supplies the connection/URI facts through Request, the response header/status/protocol before phase3, and body slices at corresponding attachment points. Native explicit hostname basket.invalid corresponds to the same Host header. There are no rule messages or policies. All six Rust transactions return Continue at all five phases; serialization before phase1 is Ok(None).

Actual public Rust API at this checkpoint is Engine.load and Transaction::serialize_audit_json(AuditTextContext), not the no-argument/String API described in one author message. The client follows compiled source.

* apple and mango (AZ): emit valid JSON with original fruit transaction_id association, no body leakage. **Not native-compatible**: flat object vs transaction object, differing field names, string vs numeric ports, missing native mandatory request/response/is_interrupted/server_id fields. Native A/Z includes request method/http_version/hostname/uri and response http_code even without B/F. No key renaming/coercion was used to hide this difference.
* pear/plum/lime/kiwi (ACEZ): each returns typed UnsupportedSection(C) after ordinary successful processing. This is an explicitly unsupported path, not omitted body output, and is recorded as unavailable rather than compatible. Original records preserve quoted/backslash bodies, empty-vs-absent selection behavior and freshness; no claim is made that Rust implements these semantics.
* Thus 6/6 compared fixture observations differ; native has 6 records, Rust 2. This is a structural behavior discrepancy for A/Z plus an explicit deferred feature for C/E. It is not a malformed JSON spelling difference.

Original native transaction.cc lines 1567 onward, retained unchanged, directly show the mandatory transaction envelope and numeric ports plus request fields. Normalization remains limited to time_stamp/server_id first-occurrence equality classes; native equalities across six records are disclosed, not assumed guaranteed. Raw native timestamps/server identifiers are retained. Rust flat timestamp remains untouched because converting it into a native field would hide a schema difference. Deterministic IDs/URI/addresses/bodies never change. compare-after.py compares parsed JSON and rejects duplicate keys; records bind by observed identity, not output positions.

## Checks tracked separately

* Build: `cargo build --offline --manifest-path /tmp/t2406-after-client/Cargo.toml` passed at stated SHA, resolving only disposable external client's lock from repository lock. `cargo build --offline --locked --manifest-path /tmp/t2406-after-client/Cargo.toml` passed. Client lock retained. Inherited Cargo settings, no RUSTFLAGS override or target cleanup. This is a routine author measurement build, not a required independent clean admission build.
* Measurement execution: client exit 0; raw stdout/stderr retained. All intended 6 transactions actually ran; 2 JSON output records and 4 typed errors.
* Parsed comparison: `python3 compare-after.py` completed, reports incompatible; mismatches retained in after-comparison.json, never suppressed by a success exit from the reporting script.
* Fixture identity: `sha256sum -c fixtures.sha256` passes all 13 original files.
* Rust tests/§2.1, Clippy, formatting, clean-build, coverage: not run or claimed here; assigned author owns applicable checks. No dependency change or independent Safety conclusion is claimed.

## Reproduction and scope

Copy this source-only evidence directory to fresh private scratch, then run `bash reproduce-after.sh CHECKOUT_AT_EXACT_AFTER_SHA`. It reuses retained native output (no native rerun) and performs only local Rust public API calls and parsed comparison. BEFORE reproduction separately uses reproduce.sh on a fresh copy after removing only that copy's retained native audit files. No binary/object/system environment data included.

This is bounded ordinary synthetic fruit pass/log host integration only; no H, traffic, interventions, policies or security work. No new scenario was generated. A/Z quote/backslash escaping in metadata is not claimed exercised: the unchanged original IDs are fruit words and quote/backslash bodies occur only in selected currently-unsupported C/E. Selection/ordinary bytes beyond retained fixtures remain the author's grouped integration tests.

## Author handoff / §6.4 reachability

Source inspection: the new serializer reads finalized facts and connection bytes and writes through safe String/Vec/std operations; it adds no FFI call or unsafe block. Existing ordinary Engine phases can indirectly reach pre-existing FFI via compiled rules/extensions, but this fixture has no rules and therefore provides no evidence for those objects. Adding a serializer alone does not establish changed unsafe invariants. Author/reviewer must reconcile the actual changed call graph and identify any affected objects with independent per-object evidence if needed; these measurements cannot discharge §6.4. Proposed author action: implement native mandatory JSON structure using available ordinary facts or report a concrete host-fact gap; keep C/E typed unsupported unless deliberately implementing their observed semantics. Preserve raw and normalized evidence in Git (§5.5). Routine check guidance remains targeted first, separate build/tests/Clippy/fmt outcomes, reuse unaffected successes, grouped test binaries, no routine cargo clean.
