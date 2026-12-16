# T-1637 SecAction event selection: paired evidence

## Scope and inputs

Participating-author measurement, not independent verification. This records #834 / #7760511223 and #840 / #7761058422; the earlier native-only record is [../README.md](../README.md). The unchanged installed ModSecurity v3.0.17 public C++ consumer and a separate public Rust client consumed the same 134 physical rule files and `transactions.tsv`. Original minimized 01/02/03 and the 112 new action/rule × literal/nonempty-macro/present-empty/absent × update/log variants remain under `fixtures/`; SHA-256 manifests, both client sources, commands, environment, advisories/licenses, and unmodified stdout/stderr are retained beside this report. No instrumentation, interventions, security tests, or traffic.

## Reproduction and measured result

The before pair was run against `0c12112705c2544e3e5970bd8668045cf10d4122`; post-fix Rust was exported from exact checkpoint `8d5f71cb5b8b08c38f49f0d8d31ebf5bd92b6918`. Native was rebuilt from the supplied v3.0.17 installation. The isolated pair used distinct `target-before-0c121127` and `target-final-8d5f` Cargo targets, locked/offline Rust builds with `RUSTFLAGS=-D warnings`; post-fix raw results and statuses are in `raw-final/`. The reproducible setup commands and source identities are included.

All 134 fixtures were invoked against both clients (268 exit statuses, all zero); 131 native and 99 Rust loads accepted, and accepted transactions were run as fresh GET, POST, PATCH, GET transactions. Rust explicitly reports rejection for the 32 unsupported update-log/nolog cases; these failures remain visible, not swallowed. Ordered observed event projections equal for 74/134 whole fixtures (including some common rejections); this is not a whole-engine equivalence claim.

Primary event results: declared SecAction literal and nonempty macro labels now retain the declared expansion despite updates before/after/repeated/split; absent declaration still permits update-created labels and no-update has no primary event. Present-empty declared SecAction templates omit the primary event both with and without updates after the separate fix. Explicit nolog suppresses the primary event, while later ordinary TX witnesses remain. SecRule remains distinct: matched empty-label events are retained; the regression covers POST match and GET miss. IDs are ordered and the fresh final GET has no leaked transaction values. The direct primary-event projection (presence and label) matches native on all 80 core variants. Whole ordered event projections match on 74/134 overall because non-primary event fields/metadata still differ; `RULE:msg` metadata/TX behavior belongs to #845 / T1626 and remains deliberately unmodified here.

## Regression / classification

Permanent Rust tests: `cargo test -p modsec --test action_update --locked`, including declared literal update precedence and present-empty/no-update/update, SecRule match/miss, and absent-declaration update-created message. Ordinary unsupported update log/nolog remains an error (`malformed_or_unsupported_update_is_rejected`); this task does not broaden parser support. Native and Rust raw outputs, the original and added variants, all ordered IDs, and fresh transactions are retained for later independent §5.5 verification. This is evidence for the event-selection behavior only; not a Gap closure or independent review.

Bilingual ledger: [English](../README.md#t-1637-event-selection-follow-up) | [中文](../README.zh.md#t-1637-event-selection-follow-up).

Exact client build/run commands are in [commands-after.txt](commands-after.txt). Final checkpoint engineering checks are separately logged there; no official/CRS, random, coverage, performance, or unsafe acceptance is claimed.

## Action-update logging follow-up (PR #864)

The paired observations retained above showed that SecAction `log`/`nolog` action updates did not change its declared event-retention behavior, and updated `logdata` did not replace declared SecAction event data. The engine correction therefore applies these controls only to ordinary SecRule targets; SecAction still accepts the narrow syntax but preserves its own declarations. Permanent regressions now cover `log` and `nolog` with both directive orders, declared event data, ordinary SecRule control behavior, and typed rejection of argument-bearing `log`/`nolog`. At this checkpoint, `cargo test -p modsec --test action_update --locked` passes all 38 tests; all-target Clippy and nightly fmt checks pass. The post-fix paired rerun is not available from this checkout: `prepare-after.sh` fails because `Cargo.lock.before` and `rust.rs` are absent from the evidence bundle. Thus this records the measured basis and local regressions, not a new paired post-fix result or independent verification. It makes no host-callback or audit-sink claim.
