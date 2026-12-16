# HEADER-KEYED-MACRO-DUPLICATE-001: keyed header macro duplicate priority

- Category: semantic difference and regression.
- Status: implementation and author paired public-API verification complete; independent review pending.
- Scope: ordinary macro interpolation of keyed `REQUEST_HEADERS`, `REQUEST_HEADERS_NAMES`, `RESPONSE_HEADERS`, and `RESPONSE_HEADERS_NAMES`, including message/logdata, `setvar` TX assignment, later TX reads, request-phase and response-phase availability. Only scalar macro expansion is changed. Direct SecRule target candidate enumeration, candidate metadata, unkeyed variable expansion, collection counts/order, and `RESPONSE_CONTENT_TYPE` are outside this change.
- Discovery/reference: follow-up to public #751 comments 7755372859 and 7755572521. Reference is unmodified installed ModSecurity v3.0.17 (`pkg-config --modversion modsecurity` => `3.0.17`), public C++17 `ModSecurity`, `RulesSet`, and `Transaction` APIs. Rust comparison is the public `Engine`/`Request` API. Full preserved probe sources, same physical rules file and input file, both raw results and comparison outputs are in `verification/evidence/T1435/`.
- Synthetic inputs: duplicate case-variants in AB and BA order, reversed values, absent, single A/B, empty value, decoy value containing a name, and fresh transaction. Request headers are also supplied as response headers, matching only the phase-3 comparisons. GET `/orchard`, synthetic `200 HTTP/1.1`; no network traffic.

## Observed behavior

In each of the four keyed families, both native and Rust ordinary interpolation chooses the last case-insensitive matching member in supplied order and emits the selected member's stored name for `*_NAMES` or value for ordinary header families. Thus AB produces `x-Fruit-Stand` / `pear`; BA produces `X-Fruit-Stand` / `apple`. Reversing values without changing order changes only the ordinary value, not the selected name. Missing produces empty; a present empty-valued member remains present (count remains one). Single-member and fresh-transaction cases behave as expected. Both systems agree on the keyed scalar value in ordinary message, logdata, TX assignment and subsequent TX reads, in request-phase reads and later phase-3 reads. Response families are unavailable in phase 1 in this probe and available in phase 3.

The same rules deliberately compare direct selectors/collection behavior separately. Native and Rust have retained differences in matched candidate/name metadata and unkeyed collection traversal; these are not evidence about scalar macro priority and were retained in `differences.json`, not normalized away. The shared checker validates all ten input cases and targeted scalar/TX assertions; 656 retained message rows were equal after excluding explicitly identified direct/unkeyed control rules. Overall raw parity is therefore **not** claimed. Counts remain 2 for duplicate members; no members are collapsed or reordered.

## Reproduction

From repository root with local v3.0.17 development headers/library and Cargo dependencies available:

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 -Wall -Wextra -Werror verification/evidence/T1435/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1435-native
/tmp/t1435-native verification/evidence/T1435/shared.conf verification/evidence/T1435/inputs.tsv > /tmp/t1435-native.raw
cp verification/evidence/T1435/rust.rs crates/modsec/examples/t1435_probe.rs
cargo run -p modsec --example t1435_probe --locked -- verification/evidence/T1435/shared.conf verification/evidence/T1435/inputs.tsv > /tmp/t1435-rust.raw
rm crates/modsec/examples/t1435_probe.rs
```

The checked-in `native.raw` and `rust.raw` are author-run stdout from this same fixture. `check.py` depends on the decoded TSV/raw files; to regenerate decoded comparison products run `compare.py` after placing `native.raw` and `rust.raw` beside it, then run `check.py`. Native callbacks write verbose diagnostic logs to stderr, which are not part of captured stdout. Exact native build/runtime and Rust command results are documented in this record; neither uses external traffic.

## Fix and regression

`TransactionState`'s ordinary keyed header macro path scans retained matching members in reverse order for both request/response value families and request/response name families. It copies bytes without changing collection data. Permanent regression: `keyed_header_macros_choose_last_duplicate_without_changing_collections` and `keyed_header_macro_duplicate_priority_tracks_input_order_and_empty_cases` in `crates/modsec/tests/rule_messages.rs`, including both duplicate orderings, non-UTF-8 byte preservation in logdata, empty/single/absent values, phase 3, retained message/logdata and TX readback. Existing keyed selector and collection tests remain unchanged.

- Discovery SHA: `c7f8562dcf4e852fddca278ab4bb78ce79f66353`.
- Fix SHA: pending checkpoint.
- Verification: targeted `cargo test -p modsec --test rule_messages --locked` passed (84 tests) before final checkpoint; repeat on exact checkpoint. No dependency changes.
