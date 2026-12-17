# Terminal ordinary-text tag literal admission

- Status: original and T-2108 physical-ending sub-scopes implemented; independent review and integrated-main recheck pending. Other residuals below remain open.
- Class: load/retained-text compatibility difference. Scope is only a final ordinary-text `tag:'label` with its closing apostrophe absent at the eligible physical terminal boundary. This is not a general relaxation of quoted actions.
- First public report: PR #937, comment 7780515251; public reproduction record identifies integrated endpoint `08b492a0ae3730a224f4b44a91793a8619e6b618` and both preceding endpoints. It records 34 corresponding Rust load rejections. The exact original input is:

```apache
SecRuleEngine On
SecRule REQUEST_METHOD \
 "@streq PATCH" "id:97603,phase:1,pass,log,tag:'basket.note-68!"
```

- Original source and results: the input above is archived verbatim in the public comment, not reconstructed here. The comment reports native v3.0.17 accepts it, retaining rule ID 97603 and tag bytes `6261736b65742e6e6f74652d36382122` (`basket.note-68!"`); PATCH hit, POST miss and fresh PATCH hit were observed. The original Rust result was a load rejection (`invalid action list`). An author-side source-only prototype replay against the assigned pre-change source is retained in artifact `0b21507f-64bd-40e8-8bfa-667760575ea0`; its `baseline-original.log` records that rejection. This PR's permanent regression reruns the original through `Engine.load` and tests static label and transaction reads.
- Implementation: generated PEG `terminal_tag` recognizes a final tag following a complete ordinary action prefix; compiler attempts this narrow parser only after standard action parsing fails, uses existing physical-ending eligibility, and appends the recovered terminal tag after earlier tags. If an earlier closed tag prevents PEG prefix recognition, the parser tests comma/tag boundaries and requires the preceding text to parse as a complete action list. No rule IDs, expected labels, or test names are special-cased. Existing lexer/parser and compile/metadata path are reused.
- Reconstructed regressions (not part of the archived original): direct continuation LF/CRLF, terminal EOF/LF/CRLF; three-level child/middle/root EOF/LF/CRLF combinations; earlier unrelated sibling; repeated closed tags and their order; nearby malformed action/label controls. The regression checks GET-independent pass/log behavior with fresh PATCH/POST/PATCH transactions and metadata/readback. Existing shared integration target `final_unterminated_continued_action` retains the #937 unterminated-message control.
- Designer paired evidence: artifact `c6a07476-6ed1-41fe-9caf-b27cebc3a87c` is preserved under `verification/gaps/terminal-tag-literal-001/`. The measured run had 53 configurations/119 files: freshly compiled native v3.0.17 accepted 53/53; the author head accepted 45/53, with the eight differences listed in `summary.json` (six prior-sibling ending combinations and two direct earlier-tag prefixes). Among shared accepts, ordered retained labels agreed; exact input bytes, raw output, commands, provenance and source are preserved. The original was byte-recreated and matched native and author-head acceptance. This is participating-designer evidence, not independent review or a broad compatibility claim.
- Follow-up regression: after the parser fix, `cargo test -p modsec --test rule_origin --locked` ran 11 tests successfully, including a fresh `Engine.load_file` pass through all 53 measured configurations and retained-order/fresh-transaction checks for one and two earlier closed tags. This replays only the Rust side from current source; it is not a new paired native run, nor independently validates every previously measured retained field. The original native observations remain attributed to the designer measurement and #937 comment 7780515251.

### Fresh paired post-fix replay

To close the review's source-built paired-evidence gap, the fixed Rust source and installed unmodified v3.0.17 were freshly compiled and run on identical 53 synthetic fixture roots (119 physical files), including the original, direct-prefix-1/2, and all six prior-sibling residual cases. Adapter sources, raw stdout/stderr, build outputs, exact manifest, commands, library/source hashes and comparison summary are preserved in `terminal-tag-literal-001/post/` and `source/`. Neither the archived helper scripts nor archived executables were run.

Both sides accepted 53/53; both produced 560 message records and 740 tag records, and ordered message/tag records matched exactly across tested stages and four fresh transactions per configuration. The original and eight formerly rejected residual cases now retain identical ordered tag bytes, including physical LF/CRLF suffixes. This source-built paired replay resolves only those bounded fixture cases; it does not compare every host-visible result or establish broader compatibility.
- Limits: does not establish equivalence for other action forms, whitespace/escaped/quoted label variations, joined-file suffix behavior, all loader errors, or complete v3.0.17 compatibility. No unsafe or FFI production objects changed; §6.4 affected-object inventory is empty.

## Current checkpoint checks

Current implementation checkpoint: `e97275639d64a6eea32b18c3256a0210b16f6262`.

- `cargo test -p modsec --test rule_origin --locked`: 11 passed, including the measured 53-file load replay and prefix-order/fresh-transaction regression.
- `cargo test -p modsec --lib --locked`: 270 passed.
- `cargo test -p modsec --test final_unterminated_continued_action --locked`: 15 passed; retains the prior continued-message control and existing continuation coverage.
- `cargo test -p modsec --test transaction_readback --locked`: 13 passed (related public metadata/readback surface).
- `cargo build -p modsec --locked`: passed.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed after formatting-only commit `e9727563`.

These are author-side checks, not independent review or new native parity measurements. No production unsafe/FFI object changed.

### T-2108: arbitrary finite physical CR/LF runs at open-tag EOF

The generated source-map framing now conditionally removes repeated terminal CR bytes from the logical statement only when (a) the complete remaining physical source is entirely CR/LF, and (b) the generated statement parser and existing narrow terminal-tag recovery both succeed. The original physical bytes remain represented by source origins and are reattached to the retained tag. Other directives, closed terminal tags, significant trailing text, and rules followed by another statement do not enter this recovery. `rule_origin::terminal_tag_retains_bare_cr_and_extra_physical_blank_endings` exhaustively tests every CR/LF sequence of lengths 1–5 and verifies exact retained bytes; adjacent following-rule and closed-tag rejection controls remain in the same shared binary.

Participating-designer source-built comparison is archived in `terminal-tag-literal-001/t2108-run-compatibility/` (bilingual report, shared fixtures and hashes, probe sources, raw and normalized ordered results, commands/build logs, versions, and exact BEFORE/AFTER Cargo locks). BEFORE is actual task fork `cef124f45ffdefb0ed7cd6ecd2f856df14d08414`; AFTER production source is `bd24085431bfaef45df43c6c8c6b51a2204a804f`. Across 77 common physical inputs, native accepts 61, Rust accepts 35 before and 47 after, and complete load plus ordered message/tag agreement rises 51→63. All six cited open-EOF cases and six new long/mixed suffixes now agree. No accepted observation changed and no newly swallowed following rule was observed. These are participating-author measurements, not independent verification. 14 residual cases remain (text/quote, closed-CR and significant post-run text); the report distinguishes these and does not claim broad closure. Supplementary public-comment cases are overlapping and not added to the 77 count. Cross-turn temporary storage reset; exact fixture bytes were restored, so identical shared physical paths are established within each run, not continuous inode identity across turns.

Exact commands, normalization, limits, environment, all raw outcomes, and the full public counterexample body are documented in the paired report. No unsafe/FFI/dependency object changed; §6.4 affected-object inventory remains empty.

### After-quote horizontal framing follow-up (T-2048)

Public counterexample source: PR #1002, comment 7790903618 (full exact original/minimal byte constructions and independently observed native results). The generated `SecRule` PEG previously used a capture of the position before generic trailing whitespace, then required EOF; the grammar therefore rejected a legal horizontal suffix before terminal-tag recovery could see it. The repair consumes only ASCII space/tab after the closed action quote and records that exact range separately. Action text remains unchanged for ordinary action parsing. Only the existing terminal-tag recovery receives the captured padding; terminal-message recovery, quotes and other suffixes are not broadened.

Permanent tests in `crates/modsec/tests/rule_origin.rs` reproduce the public two-rule OPTIONS input and the one-rule minimal case, assert ordered retained labels/messages and fresh negative GET behavior, exercise closed padded controls/indentation/CRLF, preserve nonterminal and malformed rejection controls, and retain existing internal/pre-quote and line-ending matrices. No parser behavior for non-horizontal suffix bytes is admitted.

Fresh local native check used source-built `after-quote/native.cpp` against shared binary-exact `original.conf` and `minimal.conf` using `/usr/local` unmodified ModSecurity **3.0.17**. Command: `g++ -std=c++17 after-quote/native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o native && ./native manifest.txt`. Raw ordered output, stderr, manifest, inputs and version are retained in `after-quote/`. Native accepted both; tags include `hazel\"\t` (hex `68617a656c2209`); original retained prior duplicate tags in order. Rust previously rejected the exact after-quote minimal/original cases as recorded in cited comment 7790903618; after repair, the permanent shared integration test accepts and exercises them. This limited record does not claim a newly source-built before/after paired client run or broad native parity. Full historical paired cases remain in the evidence folder; this suffix follow-up remains attributable to its stated exact inputs.


### T-2343: trailing horizontal whitespace on ordinary next-line labels

PR #1116 comment 7804432020 (full discussion read to end by the paired Designer) reports a native-accept/Rust-reject residual for labels with trailing SPACE/TAB after ordinary next-line text. The generated `terminal_tag_suffix` grammar now admits terminal ASCII horizontal padding after the existing restricted ordinary-word label, without changing inline whitespace handling, action parsing, or statement/source boundaries. The bytes are part of the captured suffix and therefore remain in the existing retained-tag metadata path.

The existing `rule_origin::following_cr_word::ordinary_multiword_literal_suffix_is_inert_and_retains_bytes` shared test now covers `salak feijoa ` and `jabuticaba<TAB>langsat<TAB>`, plus the unpadded `blueberry` control, under LF/CRLF and absent/present final terminators. It exercises text, file, Include and ordered-source loading, retains label/message bytes, checks ordered IDs and hit/miss runtime outcomes, and retains malformed-following-record line-4 rejection. No test root/binary was added. This permanent Rust regression is not a native comparison.

Participating Designer BEFORE report/artifact: artifact `70a5a497-66f8-4f9f-b515-85b881111cf5`, SHA-256 `5db5d6e5c98a2c5d0c9dff7dea95f5ccaa07473bfeff1ae74ba529d84ed19479`. At task base `b683d28d8e2754b99e6c16f627598e5f5f3aeecf`, 300 observations (100 common physical child inputs x text/file/Include) comprised 168 equal accepts, 12 common rejects and 120 native-accept/Rust-Syntax-reject observations. It includes 76 exact public-comment configurations (verified against comment manifest; 72 residuals) and 24 altered fruit fixtures (48 residuals); ordered metadata assertions passed 13,680 accepted transaction/stage snapshots and 13,200 message records. The Designer compiled both consumers from source. This is participating evidence, not independent verification. AFTER pairing at production checkpoint `a2cfb9b9bead209e485af8b23ec9ad6a980fcdf1` is in progress; this record will be updated with its artifact and result before publication.

Scope: ordinary inert terminal label suffix only. No declarations, security policy, attack, or live-traffic testing. Production changes are safe Rust grammar only; no unsafe, FFI or dependency objects are affected (§6.4 inventory empty).
