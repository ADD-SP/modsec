# Argument count target updates (T-2853)

## Design and scope

The fixed integrated baseline is `ebf56700fc911c6e59ed9756e267a952526f665f`.
It reproduces exactly the 12 count-update load differences registered by
T2838-COUNT-TARGET-UPDATE-001: 48 original pairs, 12 differences, with the other
36 pairs agreeing. Baseline raw evidence: artifact
`54bc03ba-9fa5-4cf9-98ec-01016d8abde3`.

Native appends ordinary variable targets after the original count variable;
it does not replace cardinality with member values. Lower a supported positive
ARGS/ARGS_GET/ARGS_POST count into the existing ordered candidate evaluator:
one owned decimal count candidate, followed by positioned ordinary argument
additions. Keep count identity separate from physical argument identity.
ById, ByMsg and quoted ByTag additions share this lowering; ByMsg retains its
existing selector normalization. Selection/candidate action traversal retains
selector provenance, duplicate occurrences and caseless dictionary grouping.
Capture ranges remain paired with their owned transformed subjects, replayed
before each candidate's ordinary TX actions, and retained from the final
successful candidate in that same traversal. No rule IDs or fixture names are
recognized in production. No public API, dependency, lockfile or reference
implementation changes.

Compilation explicitly rejects unsupported count families, negation,
multiMatch, chains, custom assignment/action providers, non-TX setvar effects,
and non-argument/exclusion additions in this new path. Existing ordinary target
and standalone count behavior is preserved. The bounded tests measure ordinary
regex/numeric/string operators, capture, transformations and stable runtime
macro operands; arbitrary custom operators, geolocation, disruptive actions,
audit/persistent storage, and self-modifying runtime operands are not claimed
compatible by these observations. The separate TX-count capture fix (#1379)
and target-exclusion work (#1364) are not duplicated.

## Paired evidence and permanent regressions

Pristine `/usr/local` ModSecurity v3.0.17, verified through pkg-config and runtime
identity, is the sole oracle. The supplied archive SHA-256 matches Appendix A.
Only ordinary local synthetic transactions were used. No instrumentation,
external traffic, credentials, modified official inputs or environment-wide
logging. `provenance.txt` records versions, library hashes, allowlisted Cargo
settings and source equivalence.

- Original 48 pairs / 624 transactions: **zero differences**, including all
  12 formerly rejected count-update pairs / 156 transactions.
- Variant 252 pairs / 4536 transactions: **zero differences** across three
  update directives, six count selector shapes, seven operator/capture/transform
  variants, and 18 reused independent query/form transactions. Inputs include
  absent/empty values, mixed-case and repeated names, zero/nonzero counts,
  literal/pattern members and independent original/addition success/miss.
- Full raw source/input/native/Rust observations: artifact
  `9c74ae8f-11fe-48f6-b8e6-00513b24c27e`. Measured production source is
  `ec74c6bf176423cc7eee027b3adfad8cd050644d`; it is identical to production at
  `4812a5a4ca2304b7b752a192ff3fbc3c9d499ad8` (only tests/fixtures changed).
- Three permanent grouped `request_count::target_updates` tests replay 1092
  transactions against preserved native observations and exercise malformed /
  unsupported load paths. Original inputs remain unchanged. Targeted tests pass
  at `4812a5a4ca2304b7b752a192ff3fbc3c9d499ad8`; artifact
  `73a119e1-3092-411d-bb01-de5ba2eb730b`.
- Initial additional exploration found a real newly admitted count-update
  capture replay defect; raw failing source/observations are artifact
  `44064b63-d90e-40cc-ae71-e4d52ef5f00c`. It also records 84 bare ByTag syntax
  probe failures, excluded from engine conclusions; quoted operands restore
  the parser's existing supported syntax. Capture repair is in `ec74c6bf1`.

```
OUT=/tmp/t2853-paired bash verification/count-target-updates/reproduce.sh
cargo test -p modsec --test request_count --locked count_target_updates
```

The comparator checks load success, phase continuations, absence of intervention,
ordered callback/retained message and logdata streams, rule/phase/severity/tag
association, TX count/last/walk/snap readback and transaction identity checks.
It preserves native reason strings without demanding byte-identical wording or
source offsets. Negative controls reject changed logdata, phase and transaction
association. These are author observations, not independent signoff, formal
random verification, full HTTP/audit validation or a general compatibility proof.

## Checks, separately tracked

At source/test revision `4812a5a4ca2304b7b752a192ff3fbc3c9d499ad8`:

| Check | Command/configuration | Outcome |
| --- | --- | --- |
| Clean locked affected build | `cargo build -p modsec --locked --offline --config /tmp/t2853-vendor-config.toml` in `create_container(clean=true)`, exact Git archive extracted into empty `/tmp/t2853-clean`; no preheat/shared sccache | PASS; artifact `1ece15d1-19a1-4f32-a791-166ee76b4da0` |
| Targeted normal/boundary/error tests | `cargo test -p modsec --test request_count --locked count_target_updates` | PASS: 3 tests, 189 filtered |
| Formatting | `cargo +nightly fmt --all -- --check` | PASS; artifact `ab8bd99a-0ad2-4545-9eb3-00c82f92aa2c` |
| Existing affected regressions / §2.1 | request_count, library and modsec tests, minimal example | Scheduled separately; not yet claimed passed |
| Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | Scheduled separately; not yet claimed passed |
| Coverage | `cargo llvm-cov test -p modsec --test request_count --locked --summary-only` | Scheduled separately; no final-acceptance coverage claim |

Clean build initially stopped because the base image's offline index lacked
json-event-parser; artifact `d1375b82-879d-493a-ab4b-caa13774e6c5`. The rerun used
unchanged locked sources from local `cargo vendor --locked --offline`.
Source archive SHA-256 is
`d11f6f2597bad2a97647d292d10ee4fed83e1e70e5cd18f003490f126a32bf73`;
vendor archive SHA-256 is
`b83253ec597d9c9846cb95cd45a5c23b834cd04146acd18c34f9681478b53e91`.
Inherited Cargo flags are never replaced. No new dependency-version admission
is necessary. All Gaps remain OPEN pending merged fix and independent recheck.

## Final author checks after the GEO regression repair

Source/test revision `48e50efdd9d9e24c2d950cca364a56b183ed486d` supersedes
pending statements above. Broad tests at `775d361fde1625c249ed3a40e49aab5fc979d920`
exposed two existing GEO count-identity regressions. Restricting the new identity
projection to updated argument counts repaired them without changing existing
assertions. All 17 existing GEO tests and all three target-update tests pass.

| Check | Command/configuration | Outcome / artifact |
| --- | --- | --- |
| Clean locked affected build | `cargo build -p modsec --locked --offline --config /tmp/t2853-vendor-config.toml`, fresh `clean=true` checkout; unchanged locked local vendor, inherited flags | PASS; `f9c0a6fd-16e6-483c-a235-5453603cecab` |
| Existing affected regressions | `cargo test -p modsec --locked --offline` | PASS: 2490 passed, 15 existing ignored; `94c8750c-9b70-4d56-be55-acdf25c59dc8` |
| §2.1 example | `cargo run -p modsec --example three_transactions --locked --offline` | PASS: GET continue, POST deny 403/1001, GET continue; `1faea917-3f47-47cf-9032-2d3dd3e25a24` |
| Clippy | `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings` | PASS; `330c22a4-62ba-4a74-8e7b-03652ae537ed` |
| Formatting | `cargo +nightly fmt --all -- --check` | PASS; `d0f8262b-4da2-4380-84ad-af41117117c5` |
| Paired observations | `bash verification/count-target-updates/reproduce.sh` | PASS: 300 pairs / 5160 transactions, zero differences; `e359b3b7-13bb-4cc7-9c0a-f1533267cdd3` |

Tests/Clippy/fmt/paired commands are separately archived by successful job
`job-0000000000004956`, summary `03f01588-cb41-4c02-a6a6-3742146c9194`.
The local vendor archive used for the refreshed clean build has SHA-256
`096253d355b4c4ed5a579882622498740f2c70cc225c4d40c01a31f5b46ec807`.
Earlier request_count-only coverage at `775d361` passed with 45.41% aggregate
instrumented line coverage (not whole-suite coverage); artifact
`40989999-ac5d-4a70-a114-163044092df3`. The only subsequent production change
restricts the GEO identity branch; this earlier coverage is retained as a scoped
measurement, not a current-head or final-acceptance coverage claim. Existing
ignored tests are not counted as executed. Independent review and applicable
Safety evidence remain required; both Gaps stay OPEN.

## Indirect FFI / Safety inventory

No project unsafe block/function/impl is added or modified. Indirect FFI is
explicitly flagged for additional independent review and Safety, not waived:

- `modsec::regex::Regex::{new,with_pattern,is_match,captures}`
  and target-list NameMatch compilation/matching call unchanged safe PCRE2
  wrappers. Added owned decimal subjects and owned capture subjects change
  reachable lifetime/selection combinations; empty, duplicate, transformed,
  dynamically expanded and malformed cases are included in author fixtures.
- Prior admitted `@geoLookup` count operators can now receive appended argument
  values through the same evaluator. Conservatively affected project objects:
  `modsec::geo::GeoDatabase::{open,lookup}`, its `Drop::drop`, `unsafe impl Send`
  and `unsafe impl Sync`, plus the unchanged private C wrapper's open/lookup/
  close resource lifecycle. No unsafe contract, bound or dependency changes.
  Author paired fixtures do not cover this optional path; independent Safety
  must determine and report applicable object coverage at the published head.
- Detector FFI operators are not admitted by the original count compiler;
  this patch does not alter their admission or wrappers.

Miri cannot execute actual PCRE2/geolocation FFI. Native execution and independent
Safety evidence remain necessary for applicable paths. No author safety proof
or merge approval is claimed.
