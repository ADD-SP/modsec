# T1539-NOMATCH-PUBLIC-001 — public SecLang selection

- Category/status: semantic difference; corrected in this change, independent revalidation pending.
- Scope: public `SecRule` operator selection only. Direct `StringOperator::NoMatch` and UNIT replay's `noMatch` operation are deliberately unchanged.
- Discovery source: merged PR #802 at `ed790850fe2d8992abd427058f2dec7fe7f65290`, public comment [7758182715](https://github.com/ADD-SP/modsec/pull/802#issuecomment-7758182715), which preserves the source-only paired evidence archive and exact fixture. Its paired clients read the same physical fixture against Rust and unmodified local ModSecurity v3.0.17.
- Reference: official ModSecurity v3.0.17, Linux, `/usr/local/lib/libmodsecurity.so.3`; public source is pinned official archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Source inspection found no `noMatch` token in `seclang-scanner.ll`; internal operator instantiation does not imply public registration.

## Four-rule distinguishing input

With engine on, request-body access on, audit off, `GET /textile-check`, `Host: synthetic.local`, and `X-Textile: @noMatch linen`:

```apache
SecRule REQUEST_HEADERS:X-Textile "@noMatch linen" "id:815391,phase:1,pass,log,msg:'negative textile',setvar:TX.label=rejected"
SecRule REQUEST_HEADERS:X-Textile "!@noMatch linen" "id:815392,phase:1,pass,log,msg:'positive textile',setvar:TX.label=accepted"
SecRule TX:label "@streq accepted" "id:815393,phase:2,pass,log,msg:'accepted readback'"
SecRule TX:label "@streq rejected" "id:815394,phase:2,pass,log,msg:'rejected readback'"
```

The source archive's paired five-rule fixture adds ordinary method and URI controls (IDs 815390 and 815395); above are the four distinguishing rules. It also tests a two-value input (`@noMatch linen`, `satin`), missing/empty headers and fresh transactions.

## Observations and correction

Original public paired report: with the label input, native ordered IDs were `815390,815391,815394,815395`; Rust before correction emitted `815390,815392,815393,815395`. Native logs the negative-textile rule and phase-2 rejected readback; Rust previously logged the negated positive rule/readback. With two header values native also logged 815391, unlike pre-correction Rust. Both engines continued without intervention, showing status-only comparison was insufficient.

Cause: Rust classified every leading-`@` name as an explicit operator, including `@noMatch`; v3.0.17's public scanner does not register it, so its quoted text is an implicit Rx pattern. This change recognizes an explicit operator only when it is a supported built-in or registered extension, for this measured spelling only. Other unknown operator names retain their existing load errors; a discriminating unsupported-name assertion protects that behavior. No fixture labels or IDs are special-cased. The permanent test covers match/nonmatch labels, multiple values, empty/missing values, negation, ordered logs and later TX reads. Post-correction expected IDs for the four-rule-plus-controls test are `815390,815391,815395,815394` for the single label, `815390,815391,815392,815395,815393` for two values, `815390,815392,815395,815393` for present empty, and controls only for missing.

The direct constant-false component behavior remains covered by `operators::tests::no_match_uses_the_shared_constant_false_predicate` and UNIT replay `no_match_component_dispatch_uses_shared_operator_for_fruit_bytes`.

## Reproduction

- Rust permanent reproduction: `cargo test -p modsec --test unconditional_match --locked unregistered_nomatch_spelling_is_a_public_regex_operand`.
- Preserved original native/Rust paired source, common fixture, inputs, raw outputs, build metadata and commands: public PR #802 comment 7758182715 (bundle referenced there). The four-rule fixture above is the public minimal core; do not characterize it as the earlier six-rule scenario.
- Post-fix paired reproduction (author-side; not independent verification) is preserved in source-only archive artifact `270965c6-95b6-4724-809d-c7a68475c191` (SHA-256 `9a9e1a8fb79269aca324726fc6c527e73b12d35267203e614e927fe3a3a13b19`), linked to the original public evidence at [#802 comment 7758182715](https://github.com/ADD-SP/modsec/pull/802#issuecomment-7758182715). The paired clients compiled and ran against the same physical `four.conf` and `inputs.tsv`: both published label cases, `linen`, `linen+satin`, empty, missing, fresh `velvet`, and fresh missing (8 pairs). Rust and unmodified local v3.0.17 C++ agreed in all 16 runs on ordered IDs, messages/log events, and phase-2 TX readback. For the single label, phase 1 runs 815391 and phase 2 reads `rejected` via 815394; dual values run 815391,815392 then phase-2 815393. Empty runs 815392 then 815393; missing has no label-rule match. Fresh transactions reproduce these outcomes without leakage. Separate six-rule adjacent controls place 815390 first and 815395 last in phase 1, before phase-2 readback. Native load accepted 4/6 rules, no errors, phase return 1, no intervention; Rust load accepted and continued. Archive includes source (no binaries), fixtures, raw outputs, normalized JSON, comparison TSV, commands, and runtime/compiler/source metadata. This independently authored reproduction addresses the earlier review's missing post-fix paired run; independent review remains pending. The original reference source/client remains unmodified. No live traffic, corpus execution or instrumentation.

## Current-head paired rerun and evidence attribution

Author agent-3685 reran the supplied Rust and public C++ clients on task SHA `ac49cec74ec3a23d14c62922b79b0036accea4ed`, with the identical four-rule `four.conf` plus identical `inputs.tsv` passed to each, and likewise the separate six-rule `adjacent.conf`. Both builds/runs exited 0. The local public native version was the unmodified installed ModSecurity v3.0.17 (`pkg-config --modversion modsecurity` = `3.0.17`; official source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`). Raw stdout/stderr, exact inputs, clients, normalization and comparison tables are committed in `T1539-NOMATCH-PUBLIC-001-evidence/`; see its `CURRENT-RUN.md` for commands and scope. Eight ordered transactions per fixture matched on message IDs/text (16 total), including both original public labels, negation, empty/missing/fresh cases, ordinary adjacent controls and later phase-2 TX reads. The four-rule single-label result is `815391,815394`; two-value result `815391,815392,815393`; empty and ordinary single labels `815392,815393`; missing has none. Adjacent method and URI controls appear in phase-1 order around those rules before the phase-2 messages.

The supplied initial paired post-fix source evidence was authored by Designer participant agent-3704 and shared artifact `270965c6-95b6-4724-809d-c7a68475c191` (SHA-256 `9a9e1a8fb79269aca324726fc6c527e73b12d35267203e614e927fe3a3a13b19`), retained separately in `evidence/participant-designer/`; it is not represented as work by this author. Both datasets link to original public PR #802 comment 7758182715. This rerun is author-side, not independent verification. Limits: only the named benign synthetic values and two fixtures; no broader syntax/operator exploration, corpus, external traffic, instrumentation, audit, response, persistence or intervention behavior.
