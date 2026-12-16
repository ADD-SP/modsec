# T-1606 whole header-name paired replay

## Design and scope

The rule evaluator already replays TX effects per matching candidate for ordinary unchained collection rules. Initially this was enabled for whole `REQUEST_HEADERS_NAMES` and `RESPONSE_HEADERS_NAMES` but kept Rust's input-slice order. A paired run showed that all candidate effects were present, yet candidate order and the winning direct `msg`/`logdata` differed from v3.0.17. The root cause was in variable resolution: whole and keyed NAMES were iterated directly from the host slice, unlike ordinary header collections, which project the public native dictionary order through `header_indices()`.

`variables::header_names` now projects physical indices through that existing helper, preserving original name bytes and dictionary order for unkeyed whole request/response NAMES. Keyed NAMES resolution remains unchanged. This is a general collection-order correction, not a test-specific branch. The helper implementation and FFI contract were not modified. Whole NAMES resolution now depends on the existing C++ helper and its Rust unsafe call boundary; `variables::header_indices` and the associated call to `modsec_header_indices` are affected §6.4 verification objects. Driver was notified to assign independent safety verification. No new unsafe code was added.

## Reproduction

Use only the synthetic local files in this directory. The native client calls the v3.0.17 public C++ API; the Rust client calls the public `Engine`/`Transaction` API. Build and run both sides with:

```sh
verification/t1606-header-name-replay/reproduce.sh
python3 verification/t1606-header-name-replay/compare.py
```

The script records `pkg-config --modversion modsecurity` (3.0.17), compiles the client with `c++ -std=c++17 -O0 -Wall -Wextra -Werror` and the installed `pkg-config` flags, then runs the same four physical `.conf` files and TSV on native and Rust. `Cargo.toml` is an isolated local-path harness with its own lockfile; no dependency was added to the engine workspace. `compare.py` checks both direct rule `86101` and later reader rule `86102` `msg`/`data` plus TX hit count, trace, label and value.

`new.tsv` contains the 12 public fruit-label rows supplied with the study plus a thirteenth literal nonmatching-name edge (`Other=pear`). The input has A,B,A spellings and repeated-name variants, reverse order, unique names, empty headers, one name, fresh transactions, differing values, and lowercase transformations. Header values are deliberately independent of the names. The four `*-names-*` configs exercise request/response NAMES, with and without lowercase. `fruit.tsv` is the separate literal Apricot/Guava match/miss corpus; it includes positive/reverse/partial cases and a true unmatched-name `Mango`/`Lychee` case. Four `*-fruit-*` configs exercise the same phases and lowercase controls.

The `response-order-control.*` fixture reconstructs the exact positive row publicly described in #824 comment 7760290406 (`z-Pantry=quince;A-Crate=fig;Z-PANTRY=date;z-Pantry=`) and uses its public rule IDs 825333/825533. It is a reconstruction from the published row and IDs, not a claim to have the inaccessible original private artifact. Both direct response `msg` and `logdata` now report `A-Crate=A-Crate` as native does; the before/replay-only Rust records retain the prior `z-Pantry=z-Pantry` result.

## Paired results and limits

Environment: Linux, `pkg-config modsecurity` 3.0.17; stable Rust with `--offline --locked`; C++17. Native public output reports `LOAD 3 ERROR ` (load count 3 and an empty parser-error string; this is not a load failure) and continues through the transactions. Raw native and Rust stdout are preserved under `outcomes/`. `compare.py` reports 13/13 matching cases for each of four `*-names-*` configs (52 pairs), 8/8 for each of four `*-fruit-*` configs (32 pairs), and verifies #824 response controls 825333/825533 separately. The NAMES cases separately compare direct rule `86101` and later reader rule `86102` `msg`/`data` plus TX hit count, trace, label and value.

The supplied official source archive SHA-256 (`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`) and installed library identity were checked locally. `environment.txt` records compiler, runtime/library hashes and environment; the official ModSecurity Apache-2.0 license, libstdc++ copyright/runtime-exception text and local ModSecurity release `CHANGES` metadata are preserved. The local release notes include published security-advisory identifiers; no live advisory database was queried because this work is offline. No dependency was introduced or upgraded; `cargo audit` and `cargo deny` were not run.

For historical before/after evidence, `outcomes/*rust-before.txt` is the exact Rust harness built at parent `9ff2af01407f76338987a72ee2164aadb55d1713`; `outcomes/*rust-replay-only.txt` is the same physical harness/input on replay-only checkpoint `17001fd3e84d6845b8708e58634bfe8bc043ca81`. The current outputs include the order correction. The native oracle produced 13/13 semantic row matches with the current implementation in every mode. The before/replay-only outputs are retained even where they differ; they are not represented as passing.

This is focused author-side evidence, not a full v3.0.17 compatibility proof or an independent review. Header values, keyed selectors, chains, and direct host readback are not changed by this increment. Existing whole-value unkeyed, keyed #808/#826, chain, host-readback #824, and direct-context regressions remain in place.
