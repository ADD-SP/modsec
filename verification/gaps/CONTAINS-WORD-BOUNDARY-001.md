# CONTAINS-WORD-BOUNDARY-001

- Category: semantic difference
- Status: local correction implemented; independent review and re-verification pending
- Scope: byte-oriented ordinary `@containsWord` occurrences on benign ASCII labels; no claim for non-ASCII classification or locale behavior.
- Discovery SHA: `e386eafca433abac2775c4557c16fa760f414773`
- Native source/runtime: unmodified installed ModSecurity v3.0.17, loaded through its public API. Rule: `SecRule REQUEST_URI "@containsWord pear" "id:...,phase:1,deny,status:421"`; each synthetic URI was evaluated in an isolated transaction. The successful rule is observable as deny/status 421; no match has no intervention. The probe was compiled against `/usr/local/include` and `/usr/local/lib` with `g++ -std=c++17 ... -lmodsecurity`.
- Native outcomes: `pear`, `pear2`, `2pear`, `_pear_`, `pear-tree`, and `pear-pear` matched; `pearTree`, `spear`, and `nope` did not. Repetition matched even though the occurrence scan must consider a later bounded occurrence where applicable. Results are logged as pass/intervention, not inferred from implementation source.
- Rust regression: `crates/modsec/src/operators.rs::word_search_uses_ascii_letter_boundaries_and_raw_bytes`; it retains direct positive/negative distinctions for letter adjacency versus digit/underscore/hyphen, repeated occurrence, absence, empty operands, case, NUL, and raw bytes. Paired discriminators include `pearTree` vs `pear2` and `spear` vs `_pear_`.
- Root cause/fix: boundary predicate treated ASCII digits and underscore as word bytes. Ordinary word boundaries now classify ASCII letters as continuing and digit/underscore/punctuation as separators, while the occurrence search remains unchanged.
- Preservation note: existing inventory assertion for a word embedded between letters (`abcdefghi`/`abc` => false) is consistent and was not relaxed. Repository inventory also contains a multi-word positive, which distinguishes complete-word behavior from substring matching. No assertion was removed or weakened.
- Evidence artifacts: PR #432 description contains the native probe path `/tmp/word_probe.cpp`, build invocation, case matrix and result summary. Probe/input are local benign synthetic values. Limitation: no byte-exhaustive boundary matrix, non-ASCII/locale comparison, error-path native comparison, or fixed-main independent comparison is claimed.
- Commands: focused test `cargo test -p modsec --locked word_search_uses_ascii_letter_boundaries_and_raw_bytes`; broader workspace/build/lint/format checks were pending at initial report and are tracked in PR #432.
- Regression disposition: permanent direct operator regression retained with the implementation; independent reproduction and closure remain pending.
