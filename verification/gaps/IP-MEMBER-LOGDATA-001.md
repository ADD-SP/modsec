# IP-MEMBER-LOGDATA-001 — IP member expansion in retained logdata

- Category: semantic difference (retained message macro projection)
- Status: Rust fix implemented; independent reproduction/review pending
- Scope: `%{IP:name}` and `%{IP.name}` while expanding retained `logdata`; dynamic `setvar:ip.%{MATCHED_VAR}=...` member destination needed by the cited fixture
- Found on: `7aedf4550aeab07f88329d837808fc845eaa206e`
- Fix checkpoint: `63dbfdf6035553b96222bab7416aa2eb62a7fd51`
- Related report: merged report 7737192305 / #504, commit `add545432e61540104f6ec9160f917688a248eba`. Its original run inputs were not retrieved; do not assume they are this fixture.

## Public fixture as supplied in the #504 comment

```apache
SecRuleEngine On
SecRequestBodyAccess Off
SecRule REQUEST_HEADERS:X-Fruit-Key "@rx ^(melon|plum)$" "id:929001,phase:1,pass,nolog,setvar:ip.%{MATCHED_VAR}=ripe"
SecRule REQUEST_URI "@streq /seed" "id:929002,phase:1,pass,nolog,expirevar:ip.melon=2"
SecRule REQUEST_URI "@streq /read" "id:929003,phase:1,pass,nolog,logdata:%{IP:melon}"
```

Only synthetic fruit labels are used. The exact original configuration's `nolog` means this fixture does not retain messages for host readback; it cannot substantiate any logdata value outcome by itself. It also does not establish expiry: in the native observations the first six transactions did not hit `/seed`, and the later seed/read pair was immediate, without a timed-expiry measurement.

## Native observations (participating designer; not independent verification)

Unmodified `/usr/local` ModSecurity v3.0.17, reported archive hash matching Appendix A, with no source instrumentation. Exact original fixture loaded three rules; requests returned 1/no intervention; retained message lists were empty in all eight transactions. Separate log-enabled and appended-probe variants showed both dotted and colon spellings expand to empty for missing members and `ripe` for present members. Unbound IP values persisted across fresh transactions sharing the engine (including a separate read transaction). A supplied alternate-binding header did not bind a different namespace; explicit `initcol` variants did isolate `melon`, `plum`, and `pear`. No conclusion is claimed for expiry.

Designer evidence is now preserved under `native/`: source client, exact fixtures, environment/build metadata, raw and normalized outputs, summary, run script, and original source archive. The unchanged archive SHA-256 is `825df24e5c89c5c04c45578fcee47ea398346f1bae4d294f604d976b77fa1fcd` (artifact `46358cda-a97e-4adf-9cb0-50ecd00e0b2f`). The raw observations are attributed to the participating Designer and are not independent verification. Reproduce with `cd verification/gaps/IP-MEMBER-LOGDATA-001/native && bash run.sh`; this compiles the bundled C++ client against the local pkg-config ModSecurity. The archived inputs and actual output are retained for auditing; run.sh writes a fresh native/outcomes.txt.

## Rust regression and fix

`crates/modsec/tests/ip_member_logdata.rs` executes the matching header assignment in one transaction, then reads `%{IP:melon}` and `%{IP.melon}` in a fresh transaction; absent `plum` expands empty. The implementation resolves these selectors against the active IP collection key and preserves collection errors as typed `StateError`s. The cited `%{MATCHED_VAR}` destination is projected only for IP destinations; other non-TX destination macro behavior remains unchanged. Malformed IP member selectors remain typed invalid-macro errors. Existing IP storage/expiry paths and GLOBAL/TX resolution are not changed.

- Reproduction: `cargo test --locked -p modsec --test ip_member_logdata`
- Regression control: `cargo test --locked -p modsec --test setvar_destination_macro`
- Workspace tests: `cargo test --workspace --locked`
- Lints/format: `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo +nightly fmt --all -- --check`
- All above Rust checks passed at the final implementation checkpoint (`cargo test --workspace --locked` includes the final parameter-bundling refactor).

Limitations: no native comparison was personally rerun; no independent verifier has confirmed the designer's native results; the merged report's historical invocation is not available; expiry is explicitly untested here. The exact native reproduction is now self-contained and rerunnable. Keep the Gap open until an independent reviewer/verification confirms the relevant comparisons and prescribed review is complete; the historical merged-report invocation and expiry behavior remain unverified.
