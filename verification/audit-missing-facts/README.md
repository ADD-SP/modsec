# Configured JSON missing-fact comparison (T-2916)

Participating-author public-API reproduction, not independent verification. Benign
local synthetic POST /willow-family requests only; no network, native edits,
instrumentation, upstream fixture edits, or new dependencies.

Sources adapt the public T-2904 six-transaction schedule, with fresh willow inputs,
URIs, rule IDs, status 429, addresses and ports. Each side loads the same complete
configuration, reuses it for six transactions, and runs all five processing stages.
The runner recreates the same exclusively owned private root between engines.

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-missing-facts/reference.cc \
  $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t2916-native
CARGO_NET_OFFLINE=true cargo build -p modsec --example audit_missing_facts --locked
python3 verification/audit-missing-facts/run.py /tmp/t2916-evidence --require-equal
```

Without `--require-equal`, incomplete-fact mismatches are retained instead of
asserted equal, for BEFORE reproduction. Complete cases must always match.
The existing `verification/audit-json-sections/compare.py` normalization helper
preserves ordered/duplicate keys and normalizes only timestamps, deployment labels
and producer version labels. Its actual known-answer/mutation controls execute at
runner startup. Concurrent index offsets, lengths and MD5 are checked against
actual record files. Exact configs, stage receipts, stderr, raw files, raw records,
normalized records and selection summaries are saved per case.

BEFORE: e004aee19701ef9de863d23c588474fc4e8ffa43 engine, original JSON path.
54 groups / 324 transactions per engine (Serial/Concurrent x three part selections
x initially Off/On/RelevantOnly x complete/absent connection/absent response headers).
18 complete groups match; 36 missing-fact groups differ. Selected transactions
produce native records but Rust returns structured Serialization errors and no
record; unselected transactions complete logging. Off selects 0,3; On 0,1,3,4;
RelevantOnly 0,3,4. Native absent connection yields empty client_ip/host_ip and zero
client_port/host_port. Native absent response headers yields an empty F headers
object, not missing F. Other recorded fields and selection remain intact.

Native archive SHA256 matches Appendix A; installed pkg-config and runtime report
3.0.17. Before running, all 487 release src/headers C/C++/header/lexer/parser files
were compared bytewise with the archive; no differences. No oracle instrumentation.
Runtime defaults are observations, not fabricated connection facts. The structured
Gap remains open pending independent integrated closure.
