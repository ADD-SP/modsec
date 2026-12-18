# T-2918 ordinary IP count repair: design and self-comparison

Rapid iteration; §2.2 NOT met. Gap IP-COUNT-001 stays open. This is a bounded
literal-member repair, not complete collection compatibility. User guidance:
[ip-counts.md](../../ip-counts.md), [中文](../../ip-counts.zh-CN.md).

## Design

Use the existing compiled RequestCount path, which owns decimal subjects,
transformations, numeric/string/non-global-regex operators, capture, chain
metadata and negation. Admit IP literal and bare targets, normalize only family
and dot delimiter, preserve member spelling for MATCHED_VAR_NAME, and resolve
presence through CollectionStore::get (therefore preserving expiry and errors).
No source/test IDs or values affect production behavior. No new dependencies,
public API, generated grammar, unsafe code, global storage or locks are added.
Existing per-store synchronization is reused. No Cargo.lock changes; §6.2 age
checks for added/upgraded dependencies are not applicable.

Native bare &IP is an empty-member lookup, not bucket cardinality. In a bound
populated bucket it returns 0 unless an empty member exists. Native quoted
member text stays literal (including single quotes); lookup is case-insensitive.
Native defers initcol binding until the end of the rule, so a single rule with
both initcol and setvar writes to its old namespace. Fresh controls separate
them. Same-family literal counts do not require a new persistence model.
Regex-keyed count enumeration needs that separate design; reject explicitly
rather than claim a zero or enumerate the wrong namespace. Unions, exclusions,
multiMatch and additional operators are also not claimed repaired.

Concrete overlap checks: T-2915 changes default-action insertion, T-2917 changes
value multiMatch loop only; neither owns count admission/resolution. T-2919
changes revision parsing, outside these edits. Main e5b0e08cb00186f22fab5a7136c9457b0077ad15
was merged cleanly before final checks.

## Preserved input and reproduction

`original-count-inputs.json` contains the three *complete unchanged* inputs from
T-2914 artifact a1b0ada6-be17-4996-9762-aac41d7ceb9a (SHA256
863894a979be6ad63b82a030162c7f523c480df274f83820395ea7ac4a8b7b07).
The repair author independently ran these plus fresh controls against Rust at
original main e004aee19701ef9de863d23c588474fc4e8ffa43 in a clean default scratch
checkout and repaired source at 56f9351d7c096b61c7172e67dbf3b73b1837ed12.
Final integrated checks are recorded separately; no old result is relabelled.

```sh
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
c++ -std=c++17 verification/modsecurity-regression/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ip-full-native
python3 verification/ip-count/reproduce.py /tmp/ip-count-pairs target/debug/modsec-reference-regression-replay /tmp/ip-full-native
CARGO_NET_OFFLINE=true cargo test -p modsec --test collection_state ip_count --locked --offline
```

Output directory must not exist. To reproduce old Rust, stage only this
reproduction script and original JSON into a pristine checkout at the original
SHA; do not copy production changes. The script uses existing public API
clients and existing isolated runner, not a new production verifier. No native
patches, instrumentation, hooks, external inputs or network traffic. Synthetic
transactions and screened ordinary fixture inputs only. Known answers include
stored/empty = 1, absent = 0; two malformed targets are rejected by both; the
regex-key count discrepancy is deliberately kept as a negative control, not
reported as compatible. Collector exit zero is not a compatibility verdict.

Evidence archive: `cff152db-0221-4a36-abf6-62c5ba2d4022`, SHA256
`152c4581886117cef8590831f3d61c7a50b2d2ca076875806df8a3fda330d9f4`.
It preserves old/new raw pairs, environment, minimal native experiments, and
initial/final targeted-test logs. Corrected native provenance compared 481
source/header files to the release tar: none changed or missing; runtime and
pkg-config report 3.0.17 and release SHA256 matches Appendix A.

## Actual paired outcome and limits

15 inputs before and after. Before: 13 native-accepted IP count targets rejected
by Rust, two malformed cases rejected by both. After: 12 both-executed cases
agree in observed intervention/status and retained ordinary message sequence
(phase, rule ID, payload); two rejected by both; regex-key count still differs
at load. All subprocesses completed without adapter faults. The three original
complete inputs are among the 12 repaired executions. Fresh tests cover dot and
case aliases, empty/missing/populated/quoted/hyphenated literal keys, bare IP,
negation, unconditional operator, transformed regex capture and chained readback.

Adapters preserve all phase returns, messages, logs and host snapshots in raw
frames. Integer native returns are not equated with Rust typed outcomes.
Full debug/server/audit rendering, captures/state not exposed via later rules,
expiry timing and native cross-transaction persistence are held, not passes.
Original body-staging adapter differences are not erased. Existing matcher
comparison/normalization is used without modification; no random-count claim.

Initial self-test failures were an incorrect test import, a missing dot-alias
string-operator admission, and an attempted preexisting unsupported rule-language
IP deletion action. The import/admission were repaired. IP deletion was not
silently accepted or implemented here: final regression explicitly exercises the
supported host delete API instead. Count regression assertions remain explicit.
An initial source provenance command used the archive root as the installed
path; preserved failed metadata is superseded by corrected root mapping.

## §6.4 proposed affected scope (independent evidence required)

No direct unsafe objects changed. Project-owned indirect scope is
`modsec::geo::GeoDatabase::open`, `GeoDatabase::lookup`,
`<GeoDatabase as Drop>::drop`, `unsafe impl Send for GeoDatabase`, and
`unsafe impl Sync for GeoDatabase`: the preexisting count `@geoLookup`
admission now reaches lookup with decimal IP-count subjects. Native MMDB open,
lookup, borrowed field copying, close, and concurrent ownership/sharing need
independent coverage or explicit scope/blocker reasoning on the exact head.
The safe public module reexport is `modsec::GeoDatabase`. Regex/transformations
here are safe project Rust; PCRE2 is a dependency, not a project-owned unsafe
wrapper or marker implementation. Registered callbacks introduce no new
project-owned unsafe objects. Detector functions are not admitted for counts
and their paths are unchanged. CollectionStore::get is safe Rust with existing
RwLock; no raw references escape it. No unsafe contract or dependency invariant
is intentionally changed. Ordinary tests do not replace independent per-object
evidence; no final safety or coverage-threshold claim here.

## Recorded author checks

On integrated revision `05fc98f579714753872fc42f5433b4bd7376538b`, background
job `job-0000000000005070` ran in a fresh source checkout with inherited Cargo
settings and offline locked dependencies. Build (`cargo build -p modsec`),
collection-state tests (136 passed, including all five IP-count regressions),
workspace tests (including the §2.1 ruleset-reuse regression), modsec all-target
Clippy with `-D warnings`, nightly workspace formatting, native/replay builds,
and the 15-input paired rerun all completed successfully. Build reuse was
permitted; this was not an uncached-build claim. Paired scope and outstanding
regex-key difference are unchanged. Separate command, stdout, stderr, status,
revision and raw paired records are archived as
`eb64b2ff-b343-416d-8d84-74dd284585e0` (SHA256
`45ff1580483a970d04a4fd8a6aa9d26dc0534aef6d9bb50a658b66a024530ae4`).

`cargo llvm-cov -p modsec --test collection_state --locked --offline --summary-only`
also passed on that revision: modsec line coverage was 36.95% for this targeted
suite (not whole-workspace coverage or an acceptance-threshold claim). No code
was excluded. Unexecuted operator/body/parser/FFI branches remain outside this
suite's scope. Current main `c796b2d5439975be9dea8c5e321856ba6953ab2b` was then
integrated cleanly; its ordinary debug-result changes are outside count
admission/resolution. Final integrated checks are reported on the PR separately.

## Combined IP-count / GeoLookup regression follow-up

The existing grouped `collection_state::ip_count` module now includes two
additional permanent tests: configured/unconfigured `&IP:fruit`, `&IP:missing`
and negated bare `&IP` geo lookups, prior GEO preservation into phase 2,
transaction isolation, failed configuration followed by reuse, and 8 concurrent
workers each alternating 16 seeded/unseeded transaction pairs on shared rules.
The native counterpart is reproduced with:

```sh
python3 verification/ip-count/reproduce_geo.py /tmp/ip-count-geo target/debug/modsec-reference-regression-replay /tmp/ip-full-native
```

This narrowly screened script uses only its three built-in synthetic inputs and
the unmodified local synthetic MMDB fixture, directly invoking the two public
API adapters in separate temporary working directories. No network inputs,
resolver names, external targets, oracle patches or hooks are used. Raw frames
and stdout/stderr are saved before known-answer assertions: successful loading,
no intervention at every returned phase, the negated count miss message, and
retained-city phase-2 message only after a successful ordinary lookup. A process
or load failure fails the script; zero messages cannot satisfy its controls.
Unlike the older full runner this direct local comparison has no chroot/socket
filter. The full runner's chroot lacks `/proc/self/fd`, which the Rust MMDB
snapshot opener needs, so configured geo comparisons there produced environment
load failures, not engine evaluation evidence. Those attempts are retained
separately, not counted as successful comparisons.

Decimal `0`/`1` subjects reach `GeoDatabase::lookup` but fail its numeric-IP
parser before FFI. Seeded ordinary numeric lookups on the same shared database
exercise FFI/copying concurrently with those misses. These regressions do not
claim a count-derived successful native lookup, backend corruption coverage,
Miri evidence, or §6.4 clearance. Independent current-head safety assessment
remains required; IP-COUNT-001 stays open.

## Independent verification on current main

Independent verifier T-3009 ran on unmodified checkout `00b7c8e8157936cb7abd0bc8e87f732201116268` (branch `kon-swarm/75036c3e782b4ba58cb1becd09261d21/T-3009`; clean before this report edit). `pkg-config --modversion modsecurity` reported `3.0.17`. Rebuilt the native adapter from `verification/modsecurity-regression/native.cpp` against installed pkg-config flags, and built the Rust replay adapter with locked offline dependencies. Commands:

```sh
CARGO_NET_OFFLINE=true cargo test -p modsec --test collection_state ip_count --locked --offline
c++ -std=c++17 verification/modsecurity-regression/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ip-full-native
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
python3 verification/ip-count/reproduce.py /tmp/ip-count-pairs target/debug/modsec-reference-regression-replay /tmp/ip-full-native
python3 verification/ip-count/reproduce_geo.py /tmp/ip-count-geo target/debug/modsec-reference-regression-replay /tmp/ip-full-native
CARGO_NET_OFFLINE=true cargo clippy -p modsec --all-targets --locked --offline -- -D warnings
cargo +nightly fmt --all -- --check
```

Results: all seven IP-count integration tests passed; paired original-input/control runner completed with zero adapter faults and retained the known regex-key discrepancy (native accepts `&IP:/fruit/`, Rust rejects it), as well as known limited-channel/held comparisons described above. Geo runner's three synthetic local known-answer comparisons passed (configured seeded, configured unseeded and unconfigured unseeded), including intervention/message expectations. Clippy and fmt passed. This confirms current-main code and selected outcomes, not full semantic equivalence or safety clearance. In particular the regex-key discrepancy is a concrete unresolved incompatibility; scope limits include full audit/server/error logs, cross-transaction native persistence, all count target forms/operators, and unsafe GeoDatabase scope. Therefore IP-COUNT-001 remains open/pending, not independently verified/closed. No native source patches or external traffic were used.
