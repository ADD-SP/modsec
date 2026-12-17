# T2373 design resolution — additional public trace controls

Participating Engineering Designer evidence, NOT independent. No production edits.

## Request and endpoints

Driver requested source-level resolution of AFTER4's three mixed-repeat differences; no rerun of AFTER4. Rust exactly `7ae881880c626921e614b2b8b66199eec4a6c5e7` from primary `git rev-parse HEAD`, extracted with `git archive HEAD | tar -x -C /tmp/t2373-design-source`, then preserved public client copied only into its examples directory. Native installed unmodified v3.0.17, source-built public client. Shared physical trace.conf/labels.conf and trace.uris were consumed unchanged by both programs. Hash/inode receipts in normalized.json; previous /tmp source-only bundle was restored byte-for-byte, no cross-turn inode continuity claimed. New files remain /tmp/t2373-pair/design.

Read actual local upstream source, and verified each cited file byte-identical to the release archive (upstream-source-verification.json). Tar hash matches mission Appendix A. Installed library hash matches prior AFTER4. Versions, pkg-config flags and relevant hashes only in environment.txt; no full environment collection.

## Actual observations

16 fixed benign local transactions total: 8 each under ordinary slash-selected fruit rule and altered-label/operator-restricted rule. These are NEW controls, not repetition of original AFTER4 streams. trace.conf appends each hit's MATCHED_VAR to TX.trace with ordinary setvar; later phase-2 message exposes trace, count, hit total and last saved scalar/name. No instrumentation, multiMatch, chains, intervention calls, traffic or security tests.

Ordered full message streams agree 15/16 at AFTER4; later phase-2 messages and numeric counts agree 16/16. See raw native/Rust stdout/stderr and normalized.json. This is an observed compatibility comparison, not a successful assertion of all-stream equality. Build succeeded for Rust and C++; no product tests, fmt, Clippy, safety or coverage checks run.

Representative rows (trace prefix `start/` omitted; original payloads are in trace.uris):

| Query-name sequence | Native hit trace | Native header scalar | Rust header scalar |
|---|---|---|---|
| MeLoN,melon,MeLoN,melon | MeLoN/ melon/ MeLoN/ melon | melon | melon |
| melon,MeLoN,melon,MeLoN | melon/ MeLoN/ melon/ MeLoN | MeLoN | MeLoN |
| MeLoN,mango,melon,MeLoN | MeLoN/ melon/ MeLoN/ mango | mango | mango |
| mango,MeLoN,melon,mango | mango/ mango/ MeLoN/ melon | melon | melon |
| MeLoN,melon,MeLoN,pear | MeLoN/ melon/ MeLoN | MeLoN | melon (DIFFERENCE) |
| melon,mango,melon,mango | melon/ melon/ mango/ mango | mango | mango |
| MiRaBeLlE,mirabelle,MiRaBeLlE,mirabelle (altered operator) | MiRaBeLlE/ mirabelle/ MiRaBeLlE/ mirabelle | mirabelle | mirabelle |

Every native header scalar equals the LAST successful native candidate and the later saved scalar, not necessarily the last source query field. Odd/even mixed repeats disambiguate the proposal to choose a fixed first/last distinct spelling: neither is a general rule. Source occurrence multiplicity matters. Header and later TX are distinct observable evaluations, but native spelling does not diverge in these measured cases. Original AFTER4 native header and later TX also both were MeLoN, not MELON.

## Source mechanism and narrow design recommendation

- transaction.h initializes ArgsGetNames as translation proxy over ArgsGet; transaction.cc addArgument inserts EVERY query occurrence into ArgsGet.
- AnchoredSetVariable derives from unordered_multimap with case-insensitive MyHash/MyEqual, reserves 10; set emplaces each occurrence. Each entry carries original key spelling and distinct value/origin.
- anchored_set_variable.cc resolveRegularExpression traverses the full map, applies name regex to each ORIGINAL key, prepends matching VariableValue copies. Proxy then replaces value with that occurrence's original key without changing order.
- rule_with_operator.cc traverses that resolved list; on every successful candidate, updateMatchedVars assigns scalar and independent setvar executes. At end executeActionsAfterFullMatch evaluates logdata; performLogging copies final message. Thus non-multiMatch scalar logdata uses last success in resolved physical-occurrence order. It is not first-candidate retention or a distinct-spelling dictionary.
- AFTER4 evaluate.rs deduplicates successful contexts by exact name at ~1677, then special-cases equivalent names and picks last distinct spelling. This destroys repeated physical identity. Post-selection sorts by name cannot recover identity or represent general interleaving.

General narrow alignment: determine native collection order on the FULL list of raw ORIGINAL query key bytes, including duplicates and names not selected/matched; retain physical occurrence indices. Apply existing selector/operator/transformations while preserving that order and original identity. Keep every successful occurrence. For this ordinary slash-name route, retained scalar is the last successful candidate; per-hit actions replay in the same successful physical order; numeric selector count remains cardinality of selected entries, independent of operator successes. Do not reconstruct a collection from deduplicated successful metadata names (nor prefixed MATCHED_VAR_NAME strings), do not change value-projection, bare/literal, chain, multiMatch or regex policy. Existing typed collection order bridge already models the upstream case-insensitive multimap insertion/traversal; if newly reaching it, author must identify affected FFI/safety scope to Driver. This report is not safety evidence or an implementation patch.

## Commands and reproduction

Actually ran: `cargo build --locked -p modsec --example t2373_pair` in disposable source (build.log); `g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native` (native-build.log); a Python subprocess loop invokes those source-built clients on both config files and the exact same trace.uris, saves stdout/stderr, parses ordered OBS records, asserts unchanged physical file identity. Source-only reproduce.py implements that same loop with separate reproduction output directory and preserves historical results.

Reproduce: extract archive, then `python3 /tmp/t2373-pair/design/reproduce.py /path/to/disposable/checkout reproduced`. Verify that checkout's exact Git SHA first. Uses inherited Cargo settings, warmed targets, locked dependencies; clean SOURCE checkout, not uncached build. No cargo clean. No source/runtime instrumentation or official scenario execution. Endpoint report only; no full compatibility claim.
