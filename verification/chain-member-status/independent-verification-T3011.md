# Independent verification: CHAIN-MEMBER-STATUS-001

## Conclusion and exact revision

At current-main checkout `00b7c8e8157936cb7abd0bc8e87f732201116268` (branch
`kon-swarm/75036c3e782b4ba58cb1becd09261d21/T-3011`), independently reran the
permanent coverage, reduced public-API/native controls, and all four preserved
original fixtures. The bounded status-folding correction is independently
verified for matched status-only members in ordinary chains; the Gap remains
open and is not a full-compatibility claim.

## Commands and observations

Environment: `pkg-config --modversion modsecurity` = `3.0.17`; unmodified local
reference source `/opt/modsecurity-3.0.17` and `/usr/local` library. The official
archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
`verification/chain-member-status/original.json` remains byte-identical to the
installed issue-2423 fixture (SHA-256
`941922315483f677c22a9df012b0d2c8fac455a88c5f70fcac2f744549511af7`). All
fixtures are local and synthetic/inert; no external traffic was sent.

Commands executed from this checkout:

```sh
CARGO_NET_OFFLINE=true cargo test -p modsec --test chained_rules member_status --locked --offline
python3 verification/chain-member-status/reproduce.py /tmp/T3011-native
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
python3 verification/chain-member-status/original_pair.py /tmp/T3011-original target/debug/modsec-reference-regression-replay
```

The Rust public API permanent target ran 6 tests: all passed (including original
cases 1-3, matched member, unmatched member, failed-chain isolation, ordering and
boundaries). The native reduced fixture runner passed all 16 configurations,
including matched/miss controls and its load/argument fault controls. The paired
original replay produced native/Rust HTTP statuses: #1 `437/437`, #2 `437/437`,
#3 `437/437`, #4 `437/200`. Thus originals 1-3 reproduce the bounded correction;
#4 remains a mismatch associated with the separate TX-pattern/header-name chain
match behavior. Original full-observable assertions for Rust remain held on
cases 1-3 and failed on #4; status agreement alone is not complete compatibility.
The existing logs are partial-observable evidence and retain the original
author's evidence; generated replay results are under `/tmp/T3011-original`.

The permanent tests and source are present at the exact checkout SHA above; the
test runner compiled the workspace source at that revision. This is an
independent rerun, not reliance on the author's checkpoint or self-tests.

## Limits / disposition

No claim is made for original #4, error-log compatibility, broader status
persistence, redirects, message-family behavior, or invalid native status-range
admission. Those gaps remain as recorded in the JSON. This verification supports
the stated bounded fix only and does not close `CHAIN-MEMBER-STATUS-001`.
