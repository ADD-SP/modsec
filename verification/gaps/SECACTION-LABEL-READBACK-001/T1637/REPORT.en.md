# T-1637 SecAction event selection: paired evidence

## Scope and inputs

Participating-author measurement, not independent verification. This records #834 / #7760511223 and #840 / #7761058422; the earlier native-only record is [../README.md](../README.md). The unchanged installed ModSecurity v3.0.17 public C++ consumer and a separate public Rust client consumed the same 134 physical rule files and `transactions.tsv`. Original minimized 01/02/03 and the 112 new action/rule × literal/nonempty-macro/present-empty/absent × update/log variants remain under `fixtures/`; SHA-256 manifests, both client sources, commands, environment, advisories/licenses, and unmodified stdout/stderr are retained beside this report. No instrumentation, interventions, security tests, or traffic.

## Reproduction and measured result

The before pair was run against `0c12112705c2544e3e5970bd8668045cf10d4122`; post-fix Rust was exported from exact checkpoint `8d5f71cb5b8b08c38f49f0d8d31ebf5bd92b6918`. Native was rebuilt from the supplied v3.0.17 installation. The isolated pair used distinct `target-before-0c121127` and `target-final-8d5f` Cargo targets, locked/offline Rust builds with `RUSTFLAGS=-D warnings`; post-fix raw results and statuses are in `raw-final/`. The reproducible setup commands and source identities are included.

Before PR #864, all 134 fixtures were invoked against both clients (268 exit statuses, all zero); 131 native and 99 Rust loads accepted, and accepted transactions were run as fresh GET, POST, PATCH, GET transactions. Rust explicitly reported rejection for 32 update-log/nolog cases. Ordered event projections were equal for 74/134 whole fixtures (including some common rejections); this is not a whole-engine equivalence claim. The new exact post-fix result is recorded below.

Primary event results: declared SecAction literal and nonempty macro labels now retain the declared expansion despite updates before/after/repeated/split; absent declaration still permits update-created labels and no-update has no primary event. Present-empty declared SecAction templates omit the primary event both with and without updates after the separate fix. Explicit nolog suppresses the primary event, while later ordinary TX witnesses remain. SecRule remains distinct: matched empty-label events are retained; the regression covers POST match and GET miss. IDs are ordered and the fresh final GET has no leaked transaction values. The direct primary-event projection (presence and label) matches native on all 80 core variants. Whole ordered event projections match on 74/134 overall because non-primary event fields/metadata still differ; `RULE:msg` metadata/TX behavior belongs to #845 / T1626 and remains deliberately unmodified here.

## Regression / classification

Permanent Rust tests: `cargo test -p modsec --test action_update --locked`, including declared literal update precedence and present-empty/no-update/update, SecRule match/miss, absent-declaration update-created message, and the scoped controls described below. Other unsupported action-update names remain errors; malformed `log`/`nolog` arguments have typed rejection tests. Native and Rust raw outputs, the original and added variants, all ordered IDs, and fresh transactions are retained for later independent §5.5 verification. This is author evidence, not a Gap closure or independent review.

Bilingual ledger: [English](../README.md#t-1637-event-selection-follow-up) | [中文](../README.zh.md#t-1637-event-selection-follow-up).

Exact client build/run commands are in [commands-after.txt](commands-after.txt). Final checkpoint engineering checks are separately logged there; no official/CRS, random, coverage, performance, or unsafe acceptance is claimed.

## Action-update logging follow-up (PR #864)

The paired observations showed that explicitly declared `log`/`nolog` takes precedence over an action update for both SecAction and SecRule. With no explicit logging action, an update can change the default logging behavior. Explicitly declared `logdata` takes precedence; absent declaration allows updated event data. The engine preserves these distinctions. Permanent regressions cover both directive positions, explicit and default logging, declared and updated event data, SecRule controls, and typed rejection of argument-bearing `log`/`nolog`.

### Exact paired post-fix run

The initial attempt using the old `prepare-after.sh` failed because `Cargo.lock.before` and `rust.rs` were missing. A reproducible replacement now archives the exact final engine checkpoint `11519384784a898bd79ba2a4f6c78c37b934000b` locally and uses the checked-in public Rust client `rust-initial.rs`. `paired-pr864.sh` builds locked/offline with `RUSTFLAGS=-D warnings` in a separate `target-final-115193` directory, builds the unmodified installed native v3.0.17 client, then runs both clients against the same 134 physical configurations and ordered GET/POST/PATCH/GET transaction file. The exact command, environment, sources/input hashes, binary hashes, all stdout/stderr/status, and ordered comparison are recorded in `commands-pr864.txt`, `environment-pr864.txt`, `input-pr864.sha256`, `raw-final-115193.sha256`, `raw-final-115193/`, and `comparison-final-pr864.tsv` / `ordered-observations-final-pr864.json`.

Observed: both clients accepted 131 of 134 configurations and rejected the same three; each ran 524 ordered transactions, all 268 invocations exited zero, and all 134 configuration-level ordered retained-event projections matched. This includes SecAction explicit/default logging and logdata precedence and SecRule explicit/default controls. The comparison is limited to loading status and message records emitted by these public clients for these synthetic fixtures; it does not establish general engine equivalence, actual callback delivery, or audit-sink coverage. No instrumentation or live traffic was used. Workspace build/test, all-target Clippy, and nightly fmt outcomes at this checkpoint are listed in `commands-pr864.txt`; no official/CRS, random, performance, coverage, or unsafe acceptance is claimed.
