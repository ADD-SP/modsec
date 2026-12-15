# SecWebAppId single-quote delimiter compatibility

- Category/status: confirmed loading behavior difference; fix implemented, independent reproduction pending.
- Scope: synthetic fruit labels only; `SecWebAppId` directive parsing and effective `WEBAPPID` bytes. No live traffic or real application identifiers.
- Discovery SHA: `8419ce92c10191fa9bd82da61388178a1aa7828c`.
- Native reference: unmodified public ModSecurity v3.0.17. Designer's native probe measured 21 synthetic fixtures through both memory and file loading and read actual message bytes from logged `WEBAPPID` values. Native memory/file outputs agreed for accepted fixtures.
- Representative native observations: `'Apple'` yields `Apple` (5 bytes); `''` is accepted as empty; unmatched `'Apple` remains literal (6 bytes); `'Apple' Pear` remains the complete literal (12 bytes); bare `red apple` remains 9 bytes; `'Apple' # fruit` remains the complete literal (15 bytes); bare `Apple # fruit` remains 13 bytes. Double-quoted controls retain the historical trailing-byte behavior (e.g. `"Apple"` => `Apple"`, 6 bytes); malformed double-quoted empty, unmatched and extra-token controls reject.
- Root cause: Rust rejected any `SecWebAppId` value starting with a single quote rather than matching the native directive's narrow delimiter behavior.
- Fix: only remove a single quote at both ends; preserve unmatched or multi-token/comment-bearing single-quote text as data. Existing double quote parsing is unchanged.
- Permanent regression: `crates/modsec/tests/web_app_id.rs`; checks native-derived byte strings and explicit lengths, and memory/file parity.
- Local reproduce: `cargo test -p modsec --test web_app_id --locked`.
- Remaining limits: independent native confirmation of this Rust head, complete 21-case fixture publication, and independent review remain outstanding. Not a claim of full directive compatibility.
