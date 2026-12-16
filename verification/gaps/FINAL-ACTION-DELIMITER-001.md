# FINAL-ACTION-DELIMITER-001 — terminal message label at physical EOF

**Status: OPEN (partial implementation; independent review and verification pending).**

## Scope and sources

This record covers only the ordinary terminal `msg` label forms in the four no-terminal-newline configurations documented by public PR #783 comments [7756857000](https://github.com/ADD-SP/modsec/pull/783#issuecomment-7756857000) and [7756817676](https://github.com/ADD-SP/modsec/pull/783#issuecomment-7756817676). The measured native run is participating evidence from `agent-3623`, archived as `T1519-native-evidence.tar.gz` (SHA-256 `c2e599c5ec82f1307ab89521a90a19e59aaead5ad511482ba6da7e09da50b02c`); it is not independent verification.

The exact native fixtures, unchanged C++ client, generator, analyzer, hash list, and run driver are checked in under `verification/gaps/evidence/T-1519/`; the paired Rust client is the integration test `crates/modsec/tests/final_unterminated_continued_action.rs`. The exact originals are `SecRuleEngine On`, followed by LF or CRLF and a final line of the form:

```apache
SecRule REQUEST_METHOD "@streq GET" "id:98641,phase:1,pass,log,msg:'<label>"
```

There is no terminal newline. The initial four cases use ASCII `kiwi` or UTF-8 `🥝李`. Following review finding #6364287873, the participating designer supplied a bounded native extension (artifact `70fbcffd-fa3c-4253-87bb-6a1b7f78de0a`, SHA-256 `d23df6fcb23714bd46cb56b536f213efbf6d43d85a7410d7e7758e26e4a4c915`) with 12 further labels: `AbC7`, `Z9x2`, `17`, `204`, `梨`, `桃`, `манго`, `банан`, `🍐`, `🍒`, `A🍐`, `桃🍒`. The report includes exact fixtures and source citations. It supports a plain single-token lexical boundary for these selected examples, not universal Unicode equivalence. The native report explicitly corrects a byte typo in comment #7756857000: the displayed literal `🥝李` encodes as `f09fa59de69d8e`, not the comment's reported `f09f8c9de69d8e`. The exact original input is the literal text, without rewriting.

## Paired observations

Native C++ public API evidence used unmodified installed ModSecurity v3.0.17 (`RulesSet.load` / `loadFromUri`, `processURI`, `processRequestHeaders`, and public retained transaction rule messages). The native build was `g++ -std=c++17 -O2 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity)`. The retained driver ran all 16 archived fixture controls in file and memory modes (`./commands.sh`, then `python3 analyze.py`); analysis passed 32 isolated processes and 96 fresh GET/POST/GET transactions. The four targeted EOF cases all loaded. GET retained the exact message label plus a literal final double quote (`kiwi"` or `🥝李"`); POST retained no messages. GET/POST/fresh GET had no intervention, status 200, empty data; GET message repeated on the fresh transaction. Interior LF versus CRLF did not change the EOF message.

For all 12 extension labels, the unmodified native C++ public client was run in fresh memory and file modes for LF/CRLF, EOF, final-newline and valid-complete controls (144 processes, 432 transactions); see the extension report and its raw outputs. For Rust pairing, the permanent integration test now runs all 14 labels (the original pair plus the 12 extension examples) through memory and file clients under both LF and CRLF and checks effective messages on GET, empty messages on POST, and no intervention. The test command is:



```sh
cargo test -p modsec --test final_unterminated_continued_action --locked
```

The regression runs each enumerated no-terminal-newline input through both `Engine.load` and `Engine.load_file`, performs matching GET and nonmatching POST transactions, and asserts the retained message bytes as UTF-8 text (including the final `"`), empty nonmatch messages, and `Outcome::Continue`. It passed. A valid `msg:'kiwi'` control with a separate following `msg:'pear'` declaration remains accepted and the POST transaction retains only the second rule's `pear` message.

The Rust run preserves the deliberate boundary: the same malformed terminal label followed by a final LF remains rejected. Native accepts that separate control and retains the literal double quote plus LF (or CRLF). This newline behavior is therefore still an open mismatch, not a claim of parity. The feature does not relax an action field followed by another declaration; malformed-action regression controls continue to run in the same target.

## Implementation and limits

The generated `SecRule` parse result is still required to report a complete outer action delimiter. The lowerer now separately determines whether that final statement ends at the actual document EOF, using original source bytes and the final source-origin record (not an appended separator, logical line boundary, or Include boundary). Only at that boundary can action-list parsing interpret the unmatched final single-quoted `msg` label, returning its measured literal double-quote suffix to the normal rule-message consumer. The generated action grammar remains unchanged; malformed lists, a terminal newline, and a following declaration do not enter this path.

This does not establish the behavior of arbitrary unmatched quotes, other actions, Includes, continuations, or a following declaration after an unmatched message. No broad syntax or security probes were run. Preserve `FINAL-ACTION-DELIMITER-001` as open until independent current-head review and verification resolve the remaining scope.
