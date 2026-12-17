# T-2259 paired BEFORE / AFTER author evidence

Participating Designer agent-5339 measured these observations; **not independent verification**.

## Exact endpoints and actual findings

BEFORE: task workspace.base `d51f6b1e69ef31fa880991cc476f0ba2b0d32a51`.
AFTER: requested production checkpoint `3e2961f0a821c6e454cdb53130cf04e02cf1e077`.
This is NOT a claim about any subsequent author commit. Both source-built clients read
identical physical rule and transaction files within each run. See BEFORE.md for
scope, construction, public-example provenance, normalization and limitations.

24 configurations, six ordered transactions per accepted ruleset, five public
phase snapshots per transaction. Native v3.0.17 accepts18 both times. Rust accepts5
BEFORE,19 AFTER. All13 original load discrepancies become common accepts. AFTER
has one newly exposed loading difference and two observable message differences:

* `upper-single.conf`: `SECRULEUPDATETARGETBYMSG 'BeRrY' 'ARGS_GET:tray'` is
  rejected by native (expecting variable, line6), accepted by Rust. BEFORE both
  rejected. Successful Rust execution is not compatible load behavior.
* `key-case-miss.conf`: `SecRuleUpdateTargetByMsg BeRrY ARGS_GET:TRAY` adds the
  intended target on both. For added-only URI `/orchard?seed=fig&tray=apricot`, native reports
  `1|ARGS_GET:tray|empty/ARGS_GET:tray`; Rust reports
  `1|ARGS_GET:TRAY|empty/ARGS_GET:TRAY` in rule83502 logdata. The changed spelling
  propagates to later witness rules and phases. The fixture name is a historical
  hypothesis, NOT a claim that matching misses.
* `collection-lower.conf`: `SecRuleUpdateTargetByMsg BeRrY args_get:tray` likewise
  matches on both but native reports `ARGS_GET:tray`, Rust `args_get:tray` in
  matched-name and trace witnesses. Counts are equal; public names are not.

18 common accepts give540 paired snapshots:510 equal,30 unequal (added-only,
both, reversed transactions in the two name-spelling cases). All540 native expected
snapshots pass, but Rust expected assertions fail in these two configurations.
All accepted phase returns are native1 / Rust Ok(Continue); not compared as equal
raw representations. All native setup returns are1,1. Six native rejection cases,
five Rust rejection cases. All ordered native semantic records including load
errors are unchanged BEFORE/AFTER. The six formerly-common-reject cases therefore
no longer all agree. Exact full errors and ordered raw records are retained.

`summary-after.json` and `comparison-after.json` separate load agreement,
message equality and expected assertions. No claim that an assertion pass proves
compatibility. No typed-error, production-test, Clippy, formatting, coverage or
Safety result is claimed. Author owns production changes and tests.

## Reproduction and build checks

Extract evidence; do not regenerate fixtures. From a repository with exact commits:

```sh
cd evidence
sha256sum -c inputs.sha256
git -C /path/to/repository worktree add --detach /tmp/t2259-before d51f6b1e69ef31fa880991cc476f0ba2b0d32a51
git -C /path/to/repository worktree add --detach /tmp/t2259-after 3e2961f0a821c6e454cdb53130cf04e02cf1e077
bash run.sh /tmp/t2259-before reproduced-before /tmp/t2259-bins
python3 compare.py reproduced-before
bash run.sh /tmp/t2259-after reproduced-after /tmp/t2259-bins
python3 compare.py reproduced-after
```

Both locked Rust consumer builds PASS with RUSTFLAGS=-D warnings; both C++ builds
PASS with -Wall -Wextra -Werror. AFTER command/build records in raw/after;
allowlisted environment in versions-after.txt. Source dependencies remain locked.
No product edits or commits; only disposable checkout receives client example.
Installed unmodified public v3.0.17 is reused, not instrumented or rebuilt.

## Physical continuity limitation

Host resumed this agent in a reset workspace: original `/tmp/t2259-pairs` no longer
existed. BEFORE source-only artifact `139d8e3c-eed4-4ee1-a3e0-c740180fc380` was
restored (archive SHA256 4adbc7ba3f6f07f526e591cc0e176bbf2787946f2120a3e45b3f6a2d8ebbadba).
No fixture regenerated or changed; all preserved input SHA256 checks pass before
and after AFTER. Each AFTER client reads the same restored physical files, whose
new identities are in physical-after.txt. Original BEFORE physical identities are
retained, but **same-inode continuity across turns could not be preserved**. Do not
claim otherwise. Restored clients and metadata are the exact archived bytes.
