# T-1012 native-only measurement

Measured 2026-12-15 in private scratch container
`83c58885-9435-4004-b96e-418147deaa4c`, image provisioned for this task.
No repository edits; no Rust implementation or independent Rust verification.
All transactions are synthetic, offline public C++ API calls. No socket, traffic,
live target, security testing, instrumentation or source modifications.

## Source, environment, and reproduction

Reference: `/opt/modsecurity-3.0.17`, installed `/usr/local` library;
`pkg-config --modversion modsecurity` and public `whoAmI()` both identify 3.0.17.
Release archive `/opt/modsecurity-v3.0.17.tar.gz` SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
The original comparison recorded 483 C/C++/lexer/parser source and header files
under `src/` and `headers/` matching that archive; the one-off provenance script
was not retained, so this check is reported but is not directly replayable from
this bundle. Archive top-level directory is `modsecurity-v3.0.17`, mapped to
installed source directory without the `v`. No instrumentation or patches. Library identity, hash, linked components, package
versions and relevant environment variables are preserved in `environment.txt`.
Native build invocation in image: `./configure --prefix=/usr/local --disable-static`.
`upstream-configure.log` records component versions/options. It retains a stale
`v3.0.16-70-g19257539` configure banner; runtime and pkg-config identify 3.0.17,
and checked source/headers match the prescribed release archive.

Debian 13, g++ 14.2.0. The bundle now includes an executable replay script;
the original one-off compiled executable and build logs were not retained here.

In a fresh directory on the supplied reference image, copy this bundle and run
`./run.sh`. It reuses the exact checked-in fixture and input files, compiles the
public API client with:

```sh
g++ -std=c++17 -Wall -Wextra -Werror client.cpp \
  $(pkg-config --cflags --libs modsecurity) -o client
```

Then each fixture is loaded by `RulesSet::loadFromUri`, and each line of
`inputs.txt` is passed as the URI to `processURI(uri, "GET", "1.1")`, followed by
`processRequestHeaders()`. One ruleset is reused with independent transactions
in input-file order. `tx.m_rulesMessages` is read immediately after that phase,
using public `modsecurity/rule_message.h`, `m_rule.m_ruleId`, `m_message`, `m_data`.
No private fields, callbacks or instrumentation are used. The native default
server-log output is preserved verbatim along with the retained-label output.

## Exact scope and observations

Original measurement: 16 load fixtures; 14 accepted, 2 rejected; 182 completed
transactions. Every executed `processURI` and `processRequestHeaders` returned 1.
Compilation passed with warnings as errors. Every client process exited 0
(`exits.tsv`); a rejected load is reported as `load=-1`, not inferred from
process exit. In a new temporary directory, `./run.sh` was rehearsed against
the supplied local install: version reported v3.0.17 and all 16 fixture client
processes exited 0. The resulting `reproduced/` files are fresh raw output; the
two bad-target files should contain the expected `load=-1` diagnostics.

Shared config: engine On, request-body access Off, audit engine Off.
Original selector `ARGS:pear`, operator `@streq ripe`, `phase:1,pass,log`.
Rule labels are `fruit-6101` through `fruit-6105` and logdata expands
`%{MATCHED_VAR_NAME}=%{MATCHED_VAR}`. Tags in order:

| Rule ID | Tag |
|---|---|
|6101|apple|
|6102|Apple|
|6103|apple/pie|
|6104|pineapple|
|6105|banana|

Update: `SecRuleUpdateTargetByTag "apple" "ARGS:plum"`.

- Baseline: pear=ripe produces all five labels, plum=ripe none.
- Both `before.conf` and `after.conf` accept (load=5). pear=ripe still produces
  all five labels. plum=ripe produces only fruit-6101 with data ARGS:plum=ripe.
  Therefore the original positive target is retained and the additional target
  is effective regardless of placing this directive before or after rules.
- Case/prefix: Apple, apple/pie and pineapple labels do NOT appear for plum=ripe;
  banana also does not appear. These five literal tags demonstrate exact,
  case-sensitive selection within this measured scope, not prefix/substring.
- Both pear=ripe and plum=ripe produce one label per matching rule, not two
  fruit-6101 labels. fruit-6101's data is ARGS:plum=ripe in either URI key order.
  Other four labels remain ARGS:pear=ripe, in original rule order.
- pear=green&plum=ripe produces only fruit-6101; pear=ripe&plum=green produces
  all five labels with ARGS:pear=ripe. A nonmatching added value does not erase
  the original target's match.
- peach=ripe, pear=green&plum=green, banana=ripe and bare /fruit produce NO
  labels for the single-addition fixtures. Independent transactions show no
  retained-message leakage into those controls.
- Repeating the same update before or after rules does not duplicate labels
  or change the retained data (`repeat_before`, `repeat_after`).
- Already-present/duplicate original selectors plus another plum addition
  (`already_present`, `already_duplicate`) still produce only one fruit-6101
  label, with plum data when plum matches. Adding pear to original pear likewise
  yields one label for pear and none for plum (`add_original`). This is an
  observable-label statement, not proof that native internals deduplicate.
- Original `ARGS:plum|ARGS:pear`, no update: when both match, retained data is
  ARGS:pear=ripe (`existing_reverse_baseline`). Adding plum changes this to
  ARGS:plum=ripe (`existing_reverse`). Original pear plus additions plum then
  peach retains peach when both match; reversed additions retain plum
  (`two_additions`, `two_reverse`), independent of URI key order. Interleaving
  additions plum, peach, plum retains plum (`repeat_interleaved`). Thus ordering
  and re-addition are observable through final retained match data even though
  only one rule label is retained. These are positive-target order observations;
  no removal/exclusion behavior was exercised.
- Missing literal tag cherry is accepted (load=5), changes none of the five
  rules' labels (`absent_tag`).
- Bad collection `FRUIT_BASKET:plum` rejects load both before and after rules,
  with parser message “Expecting a variable” (`bad_target_before/after`).
  No transactions run against rejected rulesets.

## Evidence map and normalization

`fixtures/*.conf`: exact loaded text. `inputs.txt`: exact URI strings and order.
`client.cpp`: client source; the executable is built locally by `run.sh` and is
not stored in the evidence bundle.
`run.sh`: executable replay of the supplied inputs and fixtures; it writes
raw stdout/stderr and process statuses under `reproduced/`. No generator or
source-provenance script is included. `out/*.txt` preserves original merged
stdout/stderr, including default native server logs and nondeterministic IDs.
`out/*.retained` preserves the complete measured public observation for each
fixture: version, load result/error, URI, phase return values, message count,
and every ordered rule ID/label/data record. These 16 files are the full actual
comparison data; there is no `retained.json` file. On replay, `run.sh` extracts
the same public fields into `reproduced/*.retained` and `check_results.py`
asserts exact equality against every recorded observation. It also runs a
mutation KAT: a temporary synthetic expected label is changed from `fruit-6101`
to `fruit-9999`, and the checker must fail. Thus replay asserts measured native
results, not merely compilation or process exit. Raw logs are preserved but not
compared byte-for-byte because transaction IDs and diagnostics may vary; the
retained views omit server-log lines and make no claim about log parity.

## License/advisory/source check and limitations

The local upstream LICENSE is Apache-2.0, copied as `upstream-LICENSE.txt`.
Local upstream SECURITY.md and release notes were consulted and preserved.
Release v3.0.17 notes list fixed published advisories
GHSA-cxqf-vgrr-xxrv, GHSA-2vqc-36qp-ccmw, GHSA-jx3r-phvx-2jmj,
GHSA-vmg8-j66p-vgvw, GHSA-5m93-4h75-3p2w, GHSA-qrch-pjfr-9g47,
GHSA-4j47-8qcr-jf59 and GHSA-5pww-8rfg-9crf. This is a local release-source
metadata check, not an exhaustive/current online advisory scan or security
assessment. No dependencies were added, upgraded, or linked into production.
No Cargo commands apply to this native-only measurement.

Only ordinary positive selectors, literal fruit tags, phase-1 log/pass rules,
query arguments and public retained labels were measured. No claims about
removals, exclusions, chains, body inputs, regex tags, macros, disruptions,
full transaction lifecycle/audit logging, internal deduplication or all possible
side effects. No Rust parity claim: author must retain permanent regressions
and run their applicable build/tests/Clippy/formatting checks separately.
