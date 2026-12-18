# Bounded skipAfter debug observation

Author-side evidence, not independent confirmation. Baseline is
`194a6a9220123d562d50b0b95897dc3f5bf896ce` (also verified for the granted
T-2678 checkout; no files from it were needed). Fresh public C++ and Rust
clients use only GET/POST/HEAD/GET and garden labels in the same complete
`garden.conf`, with no native source modification or operator replay.

Run `bash verification/skip-after-debug/run.sh`. The script rebuilds both clients
and overwrites only narrow local evidence. The historical `rust.before.raw`
was produced by the new example before changing production code. `compare.py`
compares 44 ordered entry/outcome records across four distinct transactions,
10 ordered retained messages, all four phase results, and Rust before/after
TX values. It explicitly checks the baseline differs only by omitted records
for reached rules 267902/267903. The first skip-bearing rule matches GET and
misses POST/HEAD; the second is not reached on GET, matches POST and misses
HEAD. The actual jumps suppress intervening rules/actions; controls before,
between markers, after both markers and a downstream TX witness remain.

Minimal distinction: `SecRule REQUEST_METHOD "@streq GET"
"id:267902,phase:1,pass,skipAfter:FERN"` followed by `SecMarker FERN`.
The general root cause is the ordinary debug action whitelist excluding
SkipAfter, not marker spelling or evaluation. The fix admits SkipAfter into
the existing safe rule classification and changes no matching/action path.

Appendix A verification (2026-12-18): archive SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
`pkg-config --modversion modsecurity` = 3.0.17; native `whoAmI` is retained in
native.raw. Installed `/usr/local/lib/libmodsecurity.so.3.0.17` and built
`/opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17` are byte-identical,
SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`.
Source `src/rule_with_operator.cc`, `src/rules_set.cc`, `src/transaction.cc`,
and `src/actions/skip_after.cc` were compared byte-for-byte with the archive
and match. No insertion/instrumentation was used. Only original logs and
public return values/messages were observed. Native timestamps/transaction
IDs are mapped in occurrence order by the comparator; no transactions are
merged. Wording, request/operand values and native skip-action diagnostic
lines are not projected into Rust.

Limits: this comparison covers only phase 1 and the stated diagnostic and
retained-message projection, not full native debug streams, native TX API
readback, host callback cross-channel chronology, arbitrary actions, chains,
multiMatch, collection selectors, persistent collections, or official suites.
Permanent Rust tests additionally cover phases 1–5, absent marker, filtering,
transaction isolation/repeat phase, custom operator call counts and errors.
Broader independent compatibility confirmation remains pending in §5.5.
