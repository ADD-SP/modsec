# SCALAR-STARTER-MULTIMATCH-001

- Category: semantic difference.
- Status: corrected locally; independent integrated confirmation pending.
- Task: T-2498.
- Discovery: public PR #1186 comment 7816780056 (integrated ee9369741b8fadff87a0c8de084e31a27372a552).
- Reproduced before fix: cf2d72fee038c890248eb7a83ab5e509c3816959.
- Scope: ordinary positive single REQUEST_URI multiMatch chain starters.
- Separate/open: interior-member semantics, other scalar targets, negated starters.
  Standalone scalar behavior and named-query ordering are not changed here.

## Observation and cause

The permanent input is `SCALAR-STARTER-MULTIMATCH-001/rules.conf`.
With `/basket?fruit=Damson&gate=ripe`, unmodified native 3.0.17 retains
two starter messages, with `1:garden>/basket:0` then
`2:garden>/basket>/basket:0`, followed by child=1 readback.
Before correction Rust retained one starter, after child=1.
A closed gate still retains native starter successes.

The evaluator previously scheduled only named-query multiMatch starters before
the remaining chain. URI starters instead used the final whole-chain commit,
collapsing successful transformation rounds and losing messages on a closed gate.
Reuse that scheduling boundary for the measured scalar URI target, keeping
collection traversal unchanged. Replay captures with their owned round subjects.
Suppress adjacent unchanged full URI rounds, not equal regex capture text:
Damson to damson changes the URI even though both captures are `/basket`.

## Permanent regression and evidence

`chained_rules::multi_match::scalar_uri_multi_match_starter_commits_before_open_or_closed_gate`
loads the identical fixture through the public safe Rust API. Seven ordered fresh
transactions cover open/closed/absent gates, lowercase identity, uppercase fruit,
uppercase path (only transformed success), miss and repeated fresh transaction.
Assertions check ordered retained messages, action/capture readback, public TX
state and continuation through all five phases. Existing tests retain standalone,
named-query, interior and error-path coverage; no assertion was removed.

Raw evidence in the adjacent directory:
- `native.cpp`, `rules.conf`, `native.out`, `native.stderr`;
- `rust-before.out` (first permanent case fails on the recorded old revision);
- `rust-after.out` (seven permanent cases pass after correction).

Native `whoAmI`: ModSecurity v3.0.17 (Linux); pkg-config: 3.0.17.
Appendix A tar SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
No instrumentation, official inputs, external traffic or security rules.
The initial native harness compile needed the public rule_message.h include;
no native observation was used from that failed compilation.

Reproduce from repository root:

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/SCALAR-STARTER-MULTIMATCH-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/scalar-native
/tmp/scalar-native verification/gaps/SCALAR-STARTER-MULTIMATCH-001/rules.conf
cargo test -p modsec --test chained_rules scalar_uri_multi_match_starter --locked -- --nocapture
```

Compare ordered `(rule_id,message,logdata)` in stdout, omitting native nondeterministic
diagnostic IDs/timestamps in stderr (retained raw). Native reports all five phase
returns and intervention; Rust asserts all five Continue outcomes.
No audit serialization, observer delivery, complete compatibility, random acceptance
or Safety conclusion is claimed. Check results are reported separately on the PR.

## Section 6.4 inventory

Safe evaluator scheduling and safe integration regression only. No unsafe
function/method/block/impl, FFI, dependency, generic bound, contract or invariant
is added or changed. The same existing operator/transform functions receive the
same legal owned subjects; only safe commit scheduling and replay change.
No direct or indirect section 6.4 object is affected.
