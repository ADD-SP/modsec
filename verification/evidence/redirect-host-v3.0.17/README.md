# T-903 local redirect observation evidence

This directory contains the participating designer's native v3.0.17 evidence extracted from artifact `77999c09-4f11-44b0-870f-c84ab2895bb2` (SHA-256 `e41670d054fbf2dcf46d1af2e4fbcb432f03db62974d676b53550cf8b65205b3`). The supplied native executable was deliberately not copied; only source, text fixtures, environment, and captured output are retained. Native observations are author-side evidence, not independent verification.

## Reproduction

On the recorded `kon-modsec:swarm-v2` environment with the unmodified v3.0.17 installed at `/usr/local` and `pkg-config modsecurity` available:

```sh
g++ -std=c++17 -Wall -Wextra -Werror client.cc -o /tmp/redirect-native $(pkg-config --cflags --libs modsecurity)
/tmp/redirect-native fixtures/default.conf
/tmp/redirect-native fixtures/status-307-before.conf
/tmp/redirect-native fixtures/status-307-after.conf
/tmp/redirect-native fixtures/nonmatch.conf
/tmp/redirect-native fixtures/deny-control.conf
```

Original `run.sh`/`client.cc` produced the archived `raw/` results for all fixture names. `/tmp/redirect-native` reads only local fixture files, passes synthetic `/fruit/apple` requests through four fresh transactions on one loaded ruleset, and reads native intervention fields. It has no network client/server, no destination-following, and no nonlocal destination. The environment, source provenance and full fixture matrix are recorded alongside this file. Original README has additional detail, but its archive-specific extraction instructions are not applicable here.

## Recorded native results

`summary.tsv` and `raw/` are the actual captured observations. On matching POST, redirect `/fruit/pear` yields URL `/fruit/pear`, status 302; GET/nonmatching input yields no intervention. Explicit statuses 301–307 were preserved in both textual orders, while tested 200, 300, 308, and 403 fell back to 302. Default action status 307 was inherited. DetectionOnly suppresses intervention while retaining rule messages; Off yields none. Deny status 403 has null URL and is distinct. Empty/missing operands and invalid/empty statuses in listed fixtures failed loading. Scope is exactly these literal local fixtures and this native setup.

## Rust counterpart and limits

Run the Rust observations from repository root:

```sh
cargo test -p modsec --test redirect_host_outcome --locked
```

The public test suite asserts typed redirect outcome and observer data (source rule, phase, status, borrowed literal path), status order/default/fallback, mode gating, nonmatch/fresh transaction, and invalid destination controls. That is a paired author-side case map, not independent comparison or exhaustive equivalence. The Rust suite does not yet match every native fixture; per-transaction `ctl:ruleEngine`, remove-by-ID behavior, all parser acceptance boundaries and some multi-step controls remain unsupported or unpaired. No §5.5 closure or compatibility-complete conclusion is claimed. All Rust redirect fixtures use literal relative fruit paths; no HTTP redirects are followed.
