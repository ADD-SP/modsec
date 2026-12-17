# SCALAR-MEMBER-MULTIMATCH-001

- Category: semantic difference (not established as a new regression).
- Status: locally corrected; independent integrated confirmation pending.
- Task: T-2522.
- Public discovery: #1209 comment 7818144308 at
  `86a3e63129e46c235c5cf6e72f3c9b55f145d0a3`.
- Reproduced before correction: `89105382f5db0b13dce2ce136301d980001b1e5e`.
- Scope: ordinary positive single REQUEST_URI multiMatch regex/string chain
  members, both interior and terminal, with ordinary TX assignments and pass/log.

## Observation, cause and correction

`published.conf` preserves the reduced public fixture verbatim. On `/DAMSON`,
native retains two empty starter-owned records, `parent`, `count=2`; Rust had
only `parent`, `count=1`. Our public-API replay adds ordinary query gate labels
without changing that difference. Both load and continue without intervention.

The evaluator collected member transformation successes but committed scalar
member actions only once. Extend the existing member scheduling boundary to
positive scalar URI regex/string members, including terminal members. Suspend
predicate traversal, commit only this member's contexts/capture snapshots and
ordinary TX actions, then resume once. Empty records belong to the starter;
completed parent text remains conditional on chain completion. Native delivers
these empty scalar-member records to the host too; enable that measured delivery
without changing the named-query member delivery path. Adjacent identical whole
URI results contribute once; equal capture text does not collapse changed URIs.
No fixture names, IDs or fruit labels are used in production decisions.

## Evidence and permanent regression

Adjacent directory `SCALAR-MEMBER-MULTIMATCH-001/` contains:

- `generate.py`, eight complete `.conf` fixtures and seven ordered `uris.txt`
  transactions (56 executions, intentional reuse not random acceptance counts).
- `native.cpp`: public unmodified installed v3.0.17 client; all five phase returns,
  intervention, retained records and public structured server-log callback.
- `native-*.txt` and `native-*.stderr`: raw records, callbacks and runtime identity.
- `rust-before.txt`: original public Rust API regression run: seven differences,
  one no-multiMatch control agrees. No failing assertion weakened.
- `rust-after.txt`: nine permanent regressions including typed load failure for an
  unknown transform; eight paired fixtures pass. Rust observation uses safe APIs.
- `environment.txt`: pinned baseline, toolchains, inherited flags, installed
  library resolution/hashes, runtime/pkg-config version, Appendix A archive hash,
  byte-for-byte comparison of released implementation/header sources.

The existing shared `chained_rules` binary includes individually selectable module
`scalar_member_rounds`. Assertions compare complete ordered `(id,message,data)`
records and callback deliveries against native, all five Continue outcomes, final
TX readback (count/path/capture/child), phase-2 readback, reused ruleset isolation,
interior open/closed gates, terminal members, two scalar members, repeated identity
transforms, return to prior spelling, path-only changes with equal captures,
string-only matches, no-multiMatch and ordinary misses. No official inputs.

Reproduce from root, inherited Cargo configuration:

```sh
d=verification/gaps/SCALAR-MEMBER-MULTIMATCH-001
python3 "$d/generate.py"
c++ -std=c++17 -Wall -Wextra -Werror "$d/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2522-native
for v in published terminal interior return identity single string two; do
  /tmp/t2522-native "$d/$v.conf" "$d/uris.txt" > "/tmp/native-$v.txt" 2> "/tmp/native-$v.stderr"
done
cargo test -p modsec --test chained_rules scalar_member_rounds --locked -- --nocapture --test-threads=1
```

## Interactions and limits

Standalone #1209, starter #1202 and named-query interior #1205 dispatch stays
separate; their existing permanent assertions are preserved. #1154 bare argument
names, #1167 pattern TX absence/negation and #1194 plural matched identity do not
share the new selector eligibility branch. Shared evaluation/retained-state code
still warrants integrated regressions; these PRs are not imported or independently
certified here. This pin already contains earlier integrated variants.

No dependencies, public API or unsafe/FFI declarations changed. Indirect §6.4
inventory: `detector::{detect_sqli,detect_xss}` can consume changed TX/match bytes
in subsequent rules; `header_bridge::ffi::header_indices` can consume later
collection projections. Driver alerted for dedicated Safety and second review.
Ordinary functional evidence does not substitute for those reports.

Finite offline benign functional comparisons only: fruit labels, pass/log, no
external traffic, official suite input, security probing, instrumentation, or
random compatibility claim. Negated rules, unions, other scalar families, other
operators and persistence are not extended. Gap remains open until independent
integrated confirmation and required review. Build/tests/format/Clippy evidence
is tracked separately in the PR; no result is inferred from this report.
