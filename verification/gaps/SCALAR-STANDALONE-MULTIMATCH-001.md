# SCALAR-STANDALONE-MULTIMATCH-001

- Category: semantic difference.
- Status: locally corrected; independent integrated confirmation pending.
- Task: T-2513.
- Discovery: PR #1202 comment 7817434693 at integrated
  `a5083b7ec9ba5b1d529ffb7740d8057956d6d4c7`.
- Reproduced before fix: `a3e7efbc42b521bb5567859d52ca2161756e1fb2`.
- Engine correction: `1aaadd65f7fe4d20623ae3ee85348ddb542919cf`.
- Scope: ordinary positive single REQUEST_URI standalone multiMatch rules.
- Separate: chain starters (#1202), interior members (#1205), negated and
  multi-selector rules, other scalar families. No expanded claim for these paths.

## Observation and root cause

The exact published no-chain PAPAYA example is `rules.conf` in the adjacent
fixture directory. For `/orchard?fruit=PAPAYA`, native v3.0.17 reports ordered
messages `solo=PAPAYA`, `solo=papaya`, `count=2;capture=papaya`.
The old Rust engine reports `solo=PAPAYA`, `count=1;capture=PAPAYA`.
Both load successfully and continue normally. This is not claimed as a regression
introduced by #1202.

The URI condition already traversed transformation rounds, but standalone URI
rules did not participate in round action/message scheduling and capture
snapshots retained the first success. Reuse the existing successful-round commit
loop for this positive single scalar target, saving each round's capture ranges
with its owned subject and restoring them immediately before actions. Suppress
adjacent unchanged **whole URI** rounds, not equal capture text. Returning to an
earlier spelling after a different result remains a new round. No fixture ID,
fruit value or expected output participates in production dispatch.

## Permanent evidence and regression

All files below are under `SCALAR-STANDALONE-MULTIMATCH-001/`:

- `rules.conf`: exact published standalone rules; `native.txt` and
  `rust-before.txt` preserve the initial six-input reproduction. The initial
  native client embedded the first six inputs (source at correction commit).
- `uris.txt`: ten ordered fresh transactions, including the published example,
  lowercase identity, mixed-case/path-only changes, miss, absent label and repeat,
  plus fresh APRICOT inputs.
- `apricot.conf`: independently chosen ordinary fruit/IDs, repeated identity
  transform and return-to-prior-spelling rounds; native counts 4/3/3.
- `single.conf`: no multiMatch control, final transformed capture only.
- `string.conf`: ordinary contains operator without capture, including a round
  that misses when the key is uppercased and subsequently matches on lowercase.
- `native.cpp`: high-level public native client; runtime version, all five phase
  returns, intervention and ordered retained `(id,message,data)` records.
- `native-{rules,apricot,single,string}.txt`: complete raw stdout/stderr, including
  existing native error-log output. `rust-after.txt` is the initial fix check;
  `rust-variants.txt` covers all five permanent targeted tests.
- `environment.txt`: toolchains, installed native version/link flags, Appendix A
  tar identity, relevant environment and base SHA. No dependency change.

`chained_rules::standalone_uri_rounds` groups five individually selectable
regressions in the existing shared binary. Forty public-API rule/input pairs
cover message order, final captures/counts, misses and transaction isolation.
Regex cases also assert TX readback and all five Continue outcomes; the string
case asserts no fabricated capture. Unknown transformation rejection is retained
as an error-path assertion. Existing starter/interior tests remain unchanged.

Reproduce from repository root (inherited Cargo flags):

```sh
d=verification/gaps/SCALAR-STANDALONE-MULTIMATCH-001
c++ -std=c++17 -Wall -Wextra -Werror "$d/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/standalone-native
for v in rules apricot single string; do
  /tmp/standalone-native "$d/$v.conf" "$d/uris.txt" > "/tmp/native-$v.txt" 2>&1
done
cargo test -p modsec --test chained_rules standalone_uri_rounds --locked -- --nocapture --test-threads=1
```

Compare ordered retained records and later count/capture readback; timestamps
and native random transaction IDs in raw diagnostic log text are not compared.
Native phases are all 1/no intervention; Rust phases Continue. No audit output is
requested (SecAuditEngine Off). This is finite author functional evidence, not
independent confirmation, official-suite execution, random acceptance, complete
compatibility or Safety certification. Only isolated synthetic pass/log requests,
no external traffic, instrumentation, official test inputs or security tests.
Build, targeted regressions, formatting and Clippy are reported separately on PR.

## Section 6.4 direct and indirect inventory

Empty: safe evaluator scheduling and owned capture snapshots only. No unsafe
function/method/block/impl, FFI, dependency, public API, contract, generic bound or
invariant is changed. The same operator/transform calls receive the same legal
owned subjects as before. Restoring owned range/subject pairs preserves their
existing validity; no reference escapes. Scheduling neither changes FFI resource
lifetimes nor Send/Sync guarantees. There are no affected objects requiring a
Safety report; ordinary functional checks are not substituted for such reports.
