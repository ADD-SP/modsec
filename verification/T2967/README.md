# T2967 — requestBodyAccess operational slice

## Design and bounded result

Production/test revision: `2c61124b3fdee5a8a8bcc0b034110f76c1d4ab5b`.
Discovery/baseline: `dec73c2b93e33a1a92050b6922a83998cacdfb9a`.
Later evidence/docs-only commits do not change the measured engine/test tree.

The missing functionality was not error wording: native accepts both preserved
`original.conf` and `reduced.conf`; baseline Rust rejects both with Syntax,
`unsupported or malformed ctl action` (lines 4 and 1). A private RuleAction now
stores BodyAccess in TransactionState on ordinary action execution. The body
phase uses that override, falling back to the immutable configured access flag.
No evaluation signatures, adapters, dependencies or Cargo.lock changed.

Native `src/actions/ctl/request_body_access.cc`, parser productions around 2797
and `src/transaction.cc` around 827 establish the load/action/body-selection
boundaries. Only unmodified `/usr/local` v3.0.17 public APIs were executed.
`pkg-config --modversion modsecurity` = 3.0.17; runtime prints
`ModSecurity v3.0.17 (Linux)`. The local distribution archive SHA256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
No source patches or instrumentation were used. Linux x86_64, rustc 1.100.1,
nightly rustfmt, inherited GNU `-D warnings`, locked offline dependencies.

## Reproduction and paired observations

```sh
c++ -std=c++17 verification/T2967/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t2967-native
/tmp/t2967-native
/tmp/t2967-native verification/T2967/original.conf
/tmp/t2967-native verification/T2967/reduced.conf
cargo test -p modsec --test request_body_contracts access_control --offline --locked
```

`native.txt` preserves the 16-row syntax/transaction matrix. Native phase return
values are successful `1`; Rust uses `Outcome::Continue`. With initial On, an
Off control on POST gives phase-two message counts GET/POST/GET = 1/0/1; with
initial Off, an On control gives 0/1/0. The only logged rule is 296702,
`body-phase`. Same-mode controls preserve the initial counts. Case variants
`on`/`OFF` behave identically. Empty, `true`, `false`, `Maybe` are rejected.
Rust's permanent 3-test module asserts the corresponding outcomes and exact
retained rule IDs, shared-policy immutability, interleaved live transactions,
fresh transactions, empty/absent bodies, SecAction and last-setting order,
invalid values and continued rejection of unimplemented responseBodyAccess.
Those last additional boundaries are Rust self-tests, not native comparisons.

For the pre-change rejection, check out the baseline, copy `baseline-loads.rs`
to `crates/modsec/tests/t2967_loads.rs` temporarily, then run
`cargo test -p modsec --test t2967_loads --offline --locked -- --nocapture`.
The probe asserts the old rejection, not compatibility. Copying the permanent
access_control module as a temporary standalone test and selecting
`conditional_body_access` instead fails at load on baseline (expected failure).
Original inputs and expectations have not been weakened.

## Checks and raw evidence

All checks below use the production/test revision above. Full logs are immutable
Swarm artifacts, referenced in `checks.json`; no binaries are committed.

* Clean, non-preheated, no-sccache container: locked offline library/example
  build passed; library tests 347 passed (including §2.1 GET/POST/GET), body
  contracts 96 passed, default-action groups 81 passed / 2 preexisting ignored.
  The ignored tests need `/opt` CRS, unavailable in scratch containers; both
  were run explicitly against the pinned local CRS checkout and passed.
* Clean affected-crate all-target Clippy passed with `-D warnings`.
* Nightly workspace fmt check passed (recorded separately).
* Targeted llvm-cov 0.9.2 on the same 3 targets passed: line coverage 70.97%
  overall, compile 49.70%, evaluate 50.77%, lib 71.90%, state 72.63%, body
  policy 95.99%. No exclusions. This is a narrow suite measurement, not a
  whole-workspace/final acceptance coverage result. Broad unrelated evaluator
  branches are not covered by this run.

The clean container initially lacked a locked json-event-parser registry entry;
its first offline attempt stopped before compilation. The existing local Cargo
registry cache was copied in (no network), then the clean checks passed. No
`target` was deleted, flags overridden or dependency version changed.

## Unsafe impact inventory (implementation assessment, not Safety approval)

No unsafe blocks, unsafe functions, unsafe impls or FFI declarations were added
or edited. Existing self-written unsafe-bearing safe interfaces potentially
reached by phase-two rules after transaction-local enablement:

* `modsec::detector::detect_sqli` and `detect_xss`: receive the same live,
  initialized length-delimited slices as configured access On. No call-duration,
  empty-input storage, return classification or cross-thread behavior changes.
* `modsec::geo::GeoDatabase::lookup`: same owned database handle, numeric-address
  validation, mutex through copying, and borrowed native-record lifetime.
* `modsec::geo::GeoDatabase::open`, `<GeoDatabase as Drop>::drop`, and
  `unsafe impl Send/Sync for GeoDatabase`: no new load/drop/concurrency path;
  database still belongs to the immutable shared ruleset. Listed for indirect
  lifecycle completeness, not because their ownership invariant changed.

`modsec::regex::Regex` remains a safe PCRE2-crate client; no dependency change.
`modsec::xml` is pure safe roxmltree, not libxml2 FFI. This feature adds no new
unsafe input or lifetime shape versus an equivalent configured-access-On
transaction, but does add rule-selected reachability. The Driver was notified
to obtain an independent scope assessment and applicable itemized Safety evidence.

## Limits / open evidence

Gap `CTL-REQUEST-BODY-ACCESS-001` remains implemented-awaiting-independent-review,
not closed. Participating native self-measurement is not independent verification.
No complete official REG, CRS run, random batch, workspace-wide test run,
concurrent stress, parser-specific body matrix, audit/error-log comparison,
captures, persistence, repeated/later-phase controls, or broad compatibility
claim. The native helper is a temporary public-API fixture, not a production
or formal differential tool; ordinary no-control/same-mode and invalid-value
controls distinguish the claimed load/phase behavior. No production dependency
on verification code. No unsafe proof is claimed by these ordinary tests.
