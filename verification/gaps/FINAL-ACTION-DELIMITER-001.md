# FINAL-ACTION-DELIMITER-001 — terminal message label at physical EOF

**Status: OPEN (partial implementation; independent review and verification pending).**

## Scope and sources

This record covers only the ordinary terminal `msg` label forms in the four no-terminal-newline configurations documented by public PR #783 comments [7756857000](https://github.com/ADD-SP/modsec/pull/783#issuecomment-7756857000) and [7756817676](https://github.com/ADD-SP/modsec/pull/783#issuecomment-7756817676). The measured native run is participating evidence from `agent-3623`, archived as `T1519-native-evidence.tar.gz` (SHA-256 `c2e599c5ec82f1307ab89521a90a19e59aaead5ad511482ba6da7e09da50b02c`); it is not independent verification.

The exact native fixtures, unchanged C++ client, generator, analyzer, hash list, and run driver are checked in under `verification/gaps/evidence/T-1519/`; the paired Rust client is the integration test `crates/modsec/tests/final_unterminated_continued_action.rs`. The exact originals are `SecRuleEngine On`, followed by LF or CRLF and a final line of the form:

```apache
SecRule REQUEST_METHOD "@streq GET" "id:98641,phase:1,pass,log,msg:'<label>"
```

There is no terminal newline. The initial four cases use ASCII `kiwi` or UTF-8 `🥝李`. Following review finding #6364287873, the participating designer supplied a bounded native extension (artifact `70fbcffd-fa3c-4253-87bb-6a1b7f78de0a`, SHA-256 `d23df6fcb23714bd46cb56b536f213efbf6d43d85a7410d7e7758e26e4a4c915`) with 12 further labels: `AbC7`, `Z9x2`, `17`, `204`, `梨`, `桃`, `манго`, `банан`, `🍐`, `🍒`, `A🍐`, `桃🍒`. The report includes exact fixtures and source citations. It supports a plain single-token lexical boundary for these selected examples, not universal Unicode equivalence. The native report explicitly corrects a byte typo in comment #7756857000: the displayed literal `🥝李` encodes as `f09fa59de69d8e`, not the comment's reported `f09f8c9de69d8e`. The exact original input is the literal text, without rewriting.

The lexical rationale is recorded by participating designer agent-3689 (EN/ZH report artifact `7903fc14-287e-4451-a345-21c59cf7bae9`; full executable, fixtures, raw output, pristine source snapshots and environment archive `2ec4de0e-f133-41bd-aed2-a7fd94f86eae`). It derives the implemented sufficient subset from the known action prefix and scanner state, not fruit categories: `([A-Za-z0-9] | { c >= U+0080: !c.is_whitespace() && !c.is_control() })+`. This is not the full native language or a claim that Rust `is_control` excludes all Unicode format characters. In pristine generated `scanner.cc`, all bytes `0x80..0xff` map to `yy_ec` class 1; in the active exclusive `FREE_TEXT_QUOTE_MACRO_EXPANSION` state, `[^%']` is the longest-match text alternative. For this subset plus the final double quote, UTF-8 bytes cannot synthesize ASCII `%`, apostrophe, backslash, comma, CR or LF; the scanner therefore consumes the suffix as text through the real matched-rule path (`parser.yy` -> `RunTimeString` -> `Msg` -> retained `tx.m_rulesMessages`). This reasoning is conditional on the measured prefix/state and EOF gate, not universal equivalence for other prefixes, sources or Includes.

The same designer added five bounded labels: `梨、桃` (U+3001), `梨！桃` (U+FF01), `梨★桃` (U+2605), `pin` + U+0303 + `a`, and `梨` + U+200D + `桃`. The final two exercise admitted combining-mark and format constituents; they do not establish new scanner classes. No prior 12-label native set was rerun. Designer-side paired native evidence used 30 inputs (five labels × LF/CRLF interior separator × EOF/final-LF-or-CRLF/closed controls), 60 memory/file processes and 180 GET/POST/GET transactions. All loads returned 1 with empty errors; GET retained exactly id 98641, phase 1, the label plus `22` at EOF (or plus `220a` / `220d0a` with newline), POST retained none, and fresh GET repeated; stage returns were 1, status 200 and no intervention. Five exact files, raw observations, source/env integrity and commands are in the archive. After extraction run `cd T1519-lexical-basis; bash commands.sh; python3 analyze.py; bash env.sh; sha256sum -c fixture-hashes.txt`. This is participating design evidence, not independent verification.

## Paired observations

Native C++ public API evidence used unmodified installed ModSecurity v3.0.17 (`RulesSet.load` / `loadFromUri`, `processURI`, `processRequestHeaders`, and public retained transaction rule messages). The native build was `g++ -std=c++17 -O2 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity)`. The retained driver ran all 16 archived fixture controls in file and memory modes (`./commands.sh`, then `python3 analyze.py`); analysis passed 32 isolated processes and 96 fresh GET/POST/GET transactions. The four targeted EOF cases all loaded. GET retained the exact message label plus a literal final double quote (`kiwi"` or `🥝李"`); POST retained no messages. GET/POST/fresh GET had no intervention, status 200, empty data; GET message repeated on the fresh transaction. Interior LF versus CRLF did not change the EOF message.

For all 12 extension labels, the unmodified native C++ public client was run in fresh memory and file modes for LF/CRLF, EOF, final-newline and valid-complete controls (144 processes, 432 transactions); see the extension report and its raw outputs. For Rust pairing, the permanent integration test now runs all 19 labels (the original pair, 12 extension examples, and five bounded supplement labels) through memory and file clients under both LF and CRLF and checks effective messages on GET, empty messages on POST, and no intervention. The test command is:



```sh
cargo test -p modsec --test final_unterminated_continued_action --locked
```

The regression runs each enumerated no-terminal-newline input through both `Engine.load` and `Engine.load_file`, performs matching GET and nonmatching POST transactions, and asserts the retained message bytes as UTF-8 text (including the final `"`), empty nonmatch messages, and `Outcome::Continue`. It passed. A valid `msg:'kiwi'` control with a separate following `msg:'pear'` declaration remains accepted and the POST transaction retains only the second rule's `pear` message.

The Rust run preserves the deliberate boundary: the same malformed terminal label followed by a final LF remains rejected. Native accepts that separate control and retains the literal double quote plus LF (or CRLF). This newline behavior is therefore still an open mismatch, not a claim of parity. The feature does not relax an action field followed by another declaration; malformed-action regression controls continue to run in the same target.

## Implementation and limits

The generated `SecRule` parse result is still required to report a complete outer action delimiter. The lowerer now separately determines whether that final statement ends at the actual document EOF, using original source bytes and the final source-origin record (not an appended separator, logical line boundary, or Include boundary). Only at that boundary can action-list parsing interpret the unmatched final single-quoted `msg` label, returning its measured literal double-quote suffix to the normal rule-message consumer. The generated action grammar remains unchanged; malformed lists, a terminal newline, and a following declaration do not enter this path.

This does not establish the behavior of arbitrary unmatched quotes, other actions, Includes, continuations, or a following declaration after an unmatched message. No broad syntax or security probes were run. Preserve `FINAL-ACTION-DELIMITER-001` as open until independent current-head review and verification resolve the remaining scope.

## Physical-ending continuation (PR #818, participating evidence)

The prior statement that terminal LF/CRLF remained rejected described an earlier checkpoint only. At checkpoint `ad54ad3883aefaed7f13abef04568e9f271184b1`, a supplementary native public-v3.0.17 measurement added exactly seven physical inputs for `pear!#1`; it found all 7 accepted natively and 5 accepted by Rust, with the two differences being terminal LF and CRLF in memory and file modes. Native retained `pear!#1"` plus the exact physical ending. Report `930755ff-4adc-4e8c-9c2e-1317d101ed02`; complete clients, inputs, run script, manifests, and outputs `f5ea04a1-6b63-42a8-b5a0-d1eb1827425d`. Minimal source:

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:98642,phase:1,pass,log,msg:'pear!#1"
```

The permanent Rust regression now keeps this exact input and tests EOF/LF/CRLF for memory and file loading, matching/missing/fresh GETs, retained message bytes, closed-message and following-declaration controls. Fix in PR #818 (current author head `3fa55ee9a74e5f155923a811d9fb1f45e70f2022`) derives an explicit final physical suffix from the content-end provenance and permits only empty, LF, or CRLF suffixes. It does not treat logical EOF as document EOF or admit a following declaration. `cargo test --workspace --locked` and `cargo clippy -p modsec --all-targets --locked -- -D warnings` passed at code-equivalent `2043a347750621631f4ccebeef7683a90c4b25c0`; focused 7-test integration target passed there. `cargo +nightly fmt --all -- --check` remains blocked by unchanged formatting in `action_list.rs` and `compile.rs`; touched regression was formatted. Participating measurements are not independent review/verification. Scope remains ordinary terminal message text only; no broad punctuation or SecLang equivalence claim. Gap remains OPEN pending independent current-head review and verification.

Readable supplementary test material is checked in under `verification/gaps/evidence/T-1563-pear/`: exact seven inputs and hashes, public native/Rust client source, raw client outputs, and paired outcomes (`comparison.tsv`). It contains no executables; source revision, build commands, and limitations are documented in its README.

## Source-path diagnosis and original public corpus (T-1563)

The failing path is after source framing, not rejection by generated SecRule syntax: `statement::parse` recognizes a closed outer double-quoted action field and retains its physical span; `lib.rs` admits fallback only when the final source-origin record ends at physical document EOF with suffix `""`, LF, or CRLF; `compile.rs` first calls the generated PEG action-list parser, which correctly rejects the unmatched inner apostrophe. Only then does `parse_terminal_message` recover the final `msg` free-text entry. The original `citrus.note-4!` input is now a permanent memory/file regression for EOF, LF, and CRLF; it checks exact retained bytes and GET/POST/fresh-GET behavior. The parser classification now uses bytes rather than Rust Unicode punctuation/whitespace categories, while retaining the established exclusions and malformed-list controls. Pristine v3.0.17 scanner source (`T1563-native` artifact `9c45e20f-5fc6-472f-be7c-2c4ad949d5e4`, SHA-256 `51e0909b920f7aaf76c55e92dbc920a9d021879929a483d85a6d0286291b196b`) identifies `ACTION_PREDICATE_ENDS_WITH_QUOTE` and the longest-match `FREE_TEXT_QUOTE_MACRO_EXPANSION` branch with `[^%']`; generated grammar appends that text into `RunTimeString` and `actions::Msg`. The 48 unchanged physical files were measured by the public native v3.0.17 client in memory and file modes: 84 accepted and 12 unmatched-following controls rejected in each mode, with 252 transactions on accepted loads. Author-side Rust pairing in artifact `ed3dc48d-5509-4020-91bf-4422e2f0c13c` reports 110/110 agreement over 48 originals plus 7 supplementary files at published source `3fa55ee9a74e5f155923a811d9fb1f45e70f2022`; that participating result is not an independent rerun of this head. Current local focused regression: `cargo test -p modsec --test final_unterminated_continued_action --locked` passed 7/7 and `cargo test -p modsec --lib --locked` passed 263/263 at the pre-checkpoint working tree. No broader grammar, security, or equivalence claim is made; this Gap stays OPEN pending independent review/verification.

## Continued physical-line/file-loading discrepancy (PR #878)

This section supersedes any implication above that the #868 PEG migration was behavior-preserving in observed behavior. #868 improved acceptance and message readback for comma-containing terminal labels in both memory and file loading; its “behavior-preserving” description was inaccurate as a blanket claim. The ordinary space-label case remains a separate bounded-subset gap (native accepts `msg:'yellow guava"` at EOF; Rust rejects it) and is not changed here.

Public independent post-merge report #7764488520 measured the pre-fix source at `2ffe881383ac63e88028a931505c3ae095dae9bf`. It reports 18 physical-continuation variants (three benign labels × LF/CRLF prefix × EOF/LF/CRLF ending), with native v3.0.17 accepting both memory and file methods and retaining the label, closing `"`, and exact ending; Rust memory accepted, while Rust file rejected with `line 2: invalid action list`. Its concrete no-final-newline example was:

```apache
SecRuleEngine On
SecRule REQUEST_METHOD \\
  "@streq PATCH" "id:87421,phase:1,pass,log,msg:'quince-8!#2"
```

For native file mode the report records ID 87421, phase 1, message bytes `7175696e63652d3821233222`, PATCH/GET/fresh-PATCH delivery hit/miss/hit, and no intervention; inventory readback was unchanged. The report also records the cross-method matrix, earlier ordered controls, and consistent unknown-action/following-declaration rejection. See public comment [#7764488520](https://github.com/ADD-SP/modsec/pull/868#issuecomment-7764488520) for full scope and limitations. This record does not access its non-public evidence archive or claim an independent rerun.

The source-level root cause was in file-source EOF eligibility, before the bounded terminal grammar: the loader compared a logical declaration start line with the physical-origin count and took the ending from the starting physical record. A continued declaration therefore appeared not to end at physical EOF. PR #878 fixes that mapping/eligibility error using the final mapped source-origin record and its exact ending; it does not broaden the terminal grammar or change the separate space-label issue. The permanent regression pairs memory/file loading for EOF/LF/CRLF, asserts POST deny and fresh GET behavior, while existing malformed-action/following-declaration cases remain in the same test target.

Reproduction boundary: the checked-in Rust regression and command are `cargo test -p modsec --test final_unterminated_continued_action --locked`. The full public native report supplies outcomes and the exact ordinary minimal input, but its original clients, complete fixture matrix, raw outputs, build/environment record are not reproduced in this Git update because the report's archive is not an allowed input. Consequently this is a recorded public independent finding plus a Rust regression, not a newly self-contained §5.5 paired raw-data package; gap remains OPEN pending independent current-head verification and any required evidence completion.
