# T2255-NAMES-PATTERN-001 evidence package (English)

This source-only package is the participating Designer's BEFORE evidence,
not independent verification. It was prepared on the actual task base
`08a954ffffbca112b11b8f9a093376cbdf48d0c5` and compiled both consumers from
source. It includes verbatim public #1082 comment #7800732748 and correction
#7800747051, extraction/hash verification, physical fixtures, client sources,
raw ordered stdout/stderr, normalized records, assertions and commands.

Run `sh reproduce.sh /absolute/source/checkout 08a954ffffbca112b11b8f9a093376cbdf48d0c5 before-replay`.
Only isolated synthetic GET fruit-label pass/log fixtures are used. It makes
no intervention calls or network requests. Read `REPORT.md` for exact
observations, scope, limitations and explicitly separate duplicate-control
finding. This package preserves historical BEFORE and intermediate results. The completed integrated AFTER is separately documented in `AFTER-INTEGRATED-REPORT.md` and its complete source-only archive `after-integrated-source-evidence.tar.gz`; do not treat the old pending statements below as current.

The successive Rust-only AFTER package at `paired-1ceccb28/` retains the
Designer measurements through checkpoint `1ceccb28e0c262512c783621a3edf2a191a4add1`.
It records correct counts and later TX effects but an unresolved selected
fruit-message candidate-order difference. The current candidate-context fix
is at `ca2aadfda950608f7220fee9dd4c6fdcb2311811`; it also preserves bare
`ARGS_GET_NAMES` behavior by limiting effect replay to slash patterns.
The integrated AFTER was measured at `fd5726471aacf6ca3714fd945910a6ebba85483f`, after refreshed main was integrated. The subsequently published `4e3be7944ef17c6352e93c4a6a50e82d44755c36` differs from that measured source only by rustfmt in `evaluate.rs`; tests/build checks are separately reported for the published head. See the integrated report for endpoint provenance, native-evidence reuse, raw files and limitations.
