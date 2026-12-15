# COUNT-RULE-MEMBER-001: ordinary current-rule member presence counts

Status: implemented, native reference characterized (PR #599 scope only).

## Reproduction and measured behavior

On the unmodified installed ModSecurity 3.0.17 (`pkg-config --modversion modsecurity` -> `3.0.17`), compile a tiny C++ consumer against the public API with `g++ -std=c++17 probe.cpp $(pkg-config --cflags --libs modsecurity)`. Load `verification/reference-regression/rule-member-count.rules`. Execute phase 1 with `REQUEST_METHOD=POST`, then with `GET`, using fresh transactions; inspect `Transaction::m_rulesMessages` IDs. The first rule is an ordinary `pass,log` rule with synthetic fruit message/tag. On POST, `&RULE:msg @eq 1` fires (ID 7312), while `@eq 0` does not (7313). `&RULE:rev @eq 0` and `&RULE:severity @eq 0` fire (7314, 7315). On GET the fruit rule does not match, and neither msg count rule fires: current-rule msg is absent, not a zero-valued member. Revision and severity count as zero in both cases. Repeating each transaction with a fresh transaction yields the same IDs; metadata state does not leak.

Observed native output from this fixture: POST `load=5 phase=1 count=4 ids=7311,7312,7314,7315`; GET `load=4 phase=1 count=2 ids=7314,7315`. Native emits expected server-log warnings without a callback; these do not affect results. The Rust regression test `cargo test -p modsec --test request_count --locked` exercises paired present/absent selectors and TX observations.

The scope is deliberately limited to exact `&RULE:msg`, `&RULE:rev`, `&RULE:severity` on ordinary non-chain rules. No claims for chain rules, dynamic metadata, logdata, bare collection, or other selectors.
