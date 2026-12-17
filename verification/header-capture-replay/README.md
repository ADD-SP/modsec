# Ordinary header capture effect replay (T-2572)

## Scope and provenance

Author functional QA only, using unmodified Appendix A ModSecurity 3.0.17 and
safe public Rust APIs. In-memory garden labels, pass/log, offline; no traffic,
security checks, instrumentation, official suites or archived inputs. Version,
runtime and release archive checksum observations are in `version.txt`.
Inherited Cargo flags, locked dependencies; no dependency or FFI changes.

Original public evidence: #1236 comment 7821588529,
GARDEN-HEADER-CAPTURE-REPLAY-001, observed on
690175e649c6e29bf286462353db68391682f857. Its artifact is not accessible to this
assignment; this directory independently reproduces the published reduction,
not its unavailable expanded corpus. Assigned production BEFORE:
c36e0e3a7d6680c9916d214c05e79e151212fe69. AFTER is the commit introducing
this directory (resolve with `git log -1 --format=%H -- verification/header-capture-replay`).

## Results and root cause

`minimum.conf` reproduces the exact published rule text. For Clover then Dahlia:

- Native later delivered/retained logdata: `>Clover>Dahlia;Dahlia`.
- BEFORE Rust: `>Dahlia>Dahlia;Dahlia`.
- AFTER Rust: `>Clover>Dahlia;Dahlia`.
- Immediate pick metadata agrees BEFORE/AFTER with native:
  `REQUEST_HEADERS_NAMES:Dahlia;Dahlia`.

Reversal, interleaved duplicates, reversed duplicates, single and empty controls
are preserved as physical rows in `inputs.tsv`. Twelve expanded configs cover
request/response values/NAMES, bare/literal/static-pattern selection. They add
an adjacent assignment reading the accumulated TX value, distinguishing
candidate-major action execution from assignment-major replay. All 13 accepted
configurations / 78 paired transactions agree after the fix, including retained
and delivered message/data and final captures. Permanent tests also assert
public TX readback, phase visibility, Continue outcomes, and fresh transaction
isolation. `before/` contains raw baseline/native outputs; `after/` raw Rust.

The reduction is **not a newly introduced #1236 regression** in this measured
scope. On pre-#1236 first-parent b47212a1793b97bc05815096dd9fbb539b2e69e1,
the identical standalone public client and minimum inputs produce
`>Clover>Clover;Clover` for the first transaction and immediate capture Clover.
See `before/minimum.pre1236.rust`. Thus the missing per-hit capture already
existed; #1236 corrected final capture selection but left replay using one
retained capture. Only this narrowly requested source revision/client was run;
no prior test corpus or historical evidence was consulted. Reproduce by adding
a detached worktree at that SHA, copying the unchanged `header_garden` example
into its examples directory, and running the command below with its manifest.

Snapshots now preserve each physical hit's ranges and subject separately from
retained rule metadata. Ordinary adjacent TX effects replay as candidate/action
pairs, using existing native header ordering, publishing the paired capture
immediately before RHS expansion. Literal reverse and pattern projection order
remain unchanged; no chain, multiMatch, argument-pattern, mixed-selector or
general rule engine rewrite. Existing #1236 grouped regressions pass unchanged.
#1234 author agent-6099 confirmed concrete source overlap at candidate snapshot
construction: integration must preserve the union of header and argument-pattern
branches, not replace either. No #1191/#1096 chain work is included.

## Commands and limits

```sh
sh verification/header-capture-replay/reproduce.sh /tmp/header-capture-replay
cargo test -p modsec --test request_fields --locked header_capture_replay
cargo test -p modsec --test request_fields --locked header_garden
cargo test -p modsec --test phase1 --locked section_2_1_get_post_get_ruleset_is_transaction_local
GARDEN_CONFIG="$PWD/verification/header-capture-replay/minimum.conf" \
GARDEN_INPUT="$PWD/verification/header-capture-replay/inputs.tsv" \
cargo run -p modsec --locked --example header_garden
```

Native source is a copy of the existing public header-garden adapter with a
version-only option; Rust uses the unchanged `header_garden` example. Both read
the same physical files. Every transaction processes all five phases; native
requires return 1, Rust public errors fail the client. Grouped regression also
asserts Rust Continue. `T` is transaction index, `D` callback delivery, `R`
retained message/data. No IDs/timestamps are normalized or merged. Other log
fields, audit and arbitrary action behavior are not claimed. No universal
compatibility or Safety conclusion; independent integrated verification remains
open. No direct unsafe/FFI edit; indirect consumers of changed retained TX
bytes were reported to Driver for dedicated §6.4 disposition.

An initial unquoted alternation in a static selector pattern was rejected by
native; corrected to `/^[CD]/` before comparisons. A version-only adapter draft
used whoAmI as a static method and failed compilation; fixed to an engine
instance. Neither setup failure is included in comparison counts. Build,
selected tests, formatting and Clippy outcomes are tracked separately in the PR.
