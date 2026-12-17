# RESPONSE-HEADER-REGEX-LOGDATA-001

- **Category/status:** observable semantic difference; scoped implementation is present in T-1923, independent review and post-integration confirmation pending.
- **Scope:** retained expanded `logdata` from an ordinary single `RESPONSE_HEADERS:/.../` selector that succeeds for multiple duplicate response fields. Does not change the separately observable TX replay, message, ID, tag, selector predicate, count, or readback paths.
- **Discovered:** public PR #923 comment #7779953515, reporting a comparison on product checkout `e505ad1c3466b3281ef2cad57bacf11507e62161`. The assigned common base for this repair is `e2ffdc5000108ad951f5d5de7d3b9c5760877522`.

## Reproducer and observations

The publicly reported rule is retained exactly in the paired evidence fixture:

```apache
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@rx .*" "id:893209,phase:1,pass,log,msg:'p1s9',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1s9',setvar:TX.p1s9=%{MATCHED_VAR},setvar:TX.p1s9n=%{MATCHED_VAR_NAME}"
```

With ordered fields `X-Basket=kumquat`, `Content-Type=text/plain`, `X-Basket=nectarine`, the unmodified installed v3.0.17 and the pre-fix Rust base both retained ID 893209 and the same message, tags, and TX value/name (`nectarine`, `RESPONSE_HEADERS:X-Basket`). Native logdata was `RESPONSE_HEADERS:X-Basket=nectarine`; base Rust logdata was `RESPONSE_HEADERS:X-Basket=kumquat`. Reversing the duplicate physical order changes native/candidate logdata to kumquat; the literal selector control keeps kumquat. The reconstructed X-Note analogue is native/candidate lychee versus base Rust quince. These are ordinary synthetic fruit-label pass/log observations.

The complete participating baseline/candidate paired source, fixtures, raw results, comparisons, and reproduction commands are in `verification/gaps/evidence/T1923/paired.tar.gz` (SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`). Its report marks all cases beyond the printed rule and published input description as reconstructed/new. The original private full 35-rule / 12-row / 36-snapshot fixture was not available; therefore this evidence does **not** certify all reported 10/36 original snapshots.

The participating paired run used the same physical config, TSV cases and key files for both standalone clients, installed unmodified pkg-config/runtime ModSecurity v3.0.17 (`/usr/local/lib/libmodsecurity.so.3.0.17`; reference archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`). It reports 66 label snapshots at baseline and candidate: complete equality improved from 46/66 to 61/66; all 15 formerly logdata-only differences were corrected. All common message IDs, message text, expanded logdata and ordered tags match native in the measured candidate cases. TX values, IDs/messages/tags, and native output were unchanged from baseline. Five snapshots remain different due to the distinct case-variant predicate observation recorded in `RESPONSE-HEADER-PATTERN-CASE-ASSOCIATION-001`; count observations are separately recorded in the two count records below. The complete file/report states command, source, version, inputs, raw output and comparison details.

The final public source transcription is preserved verbatim at `verification/gaps/evidence/T1923/original-public-repro.md` (public #923 comment #7780760202, supplementing #7779953515). It includes the exact original-published `labels.conf`, `counts.conf`, 12 TSV cases, keys, native and Rust observer clients, comparison script, all 10 label and 20 count mismatch snapshots, complete expanded observation instructions, historical command/config matrix and limitations. Tested integrated SHA is `e505ad1c3466b3281ef2cad57bacf11507e62161`; attached PR head `188b3cb8216c49f96d0a5b6e643f24f918a48d8c` is not that product SHA. The source transcription is not an actual rerun; the paired archive remains the separate participating baseline/candidate artifact. Original finalized bundle `3cdeb35f-4859-450a-8e68-9c586753b2f7` was reported with SHA-256 `297cf87f0fd9e94f9f9508d485449792bc52e8df64af0fce563ccd41ead4a841`; no claim that its restricted binary contents were accessed.

## Cause and implementation

In `crates/modsec/src/evaluate.rs`, ordinary retained-logdata expansion previously consumed the scalar `matched` context. For the measured duplicate regex-selector case, that scalar context differs from the final successful value context used by native retained logdata and TX effects. The fix selects `matched_values.last()` **only** for a non-chain ordinary rule with more than one successful value and one slash-delimited `RESPONSE_HEADERS` selector, and only for retained-logdata macro expansion. Literal selectors, one-candidate rules, chains, TX replay, message text, tags, IDs and transaction readbacks keep their existing contexts. Regression cases are integrated in the shared `early_response_headers` test binary.

## Reproduction and check matrix

On a checkout containing the recorded revisions, unpack `paired.tar.gz` in a private temporary directory. The embedded scripts are `baseline/reproduce.sh` and `changed/reproduce.sh`; both export the exact Rust commit, compile the standalone C++ public client with `c++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`, build the Rust public-API example with `cargo build --locked -p modsec --example probe1923`, and run both clients against identical physical fixture files. The compared fields are retained ID/message/logdata/tags and TX values/presence. The scripts do not normalize away field differences; phase results are retained and not equated (native returned 1, Rust `Continue`).

Rust checks on candidate `4796d030d07de335d6ab880f95bb4c0a9969786c`:

| Command | Configuration/scope | Result |
|---|---|---|
| `RUSTFLAGS='-D warnings' cargo test -p modsec --test early_response_headers --locked` | Clean scratch checkout with only the two committed changed files copied in | Pass, 10 tests |
| `cargo test -p modsec --test early_response_headers --locked` | Primary checkout | Pass, 10 tests |
| `cargo test -p modsec --test keyed_response_replay --locked` | Primary checkout | Pass, 1 test |
| `cargo test -p modsec --test phase1 --locked` | Primary checkout; includes §2.1 and engine normal/edge/error cases | Pass, 93 tests |
| `cargo test --workspace --locked` | Primary checkout, integrated revision | Pass; all unit, integration and doc tests |
| `RUSTFLAGS='-D warnings' cargo build --workspace --locked` | Clean scratch checkout | Pass |
| `RUSTFLAGS='-D warnings' cargo clippy --workspace --all-targets --locked` | Primary checkout | Pass |
| `cargo +nightly fmt --all -- --check` | Primary checkout | Pass |

The paired bundle's reproduction is participating-designer evidence and this author's reruns; it is **not independent main verification**, independent review, Safety evidence or Gap closure. Independent verification after integration remains required by §5.1.

## Limits and related affected objects

Finite local synthetic ASCII label cases only: no exact original private full fixture, phases 4/5, full audit sinks, arbitrary-byte msg/tag observation, concurrency, sanitizer/Miri or unsafe test. No official corpus, external traffic, instrumentation, intervention or security testing. The count mismatch and case-variant predicate discrepancy remain unresolved and must not be folded into this logdata fix. No dependencies or native production links changed.

Controls retained in the shared `early_response_headers` binary include anchored duplicate/reversal and literal selector, broader `/^X-.*$/` pattern comparison, case-distinct duplicate predicate, fresh/delayed/phase attachment, empty vs missing, and separate regex-name vs literal count assertions. The test deliberately asserts the current Rust case-predicate/count observations as regressions, not compatibility with the native result; their dedicated Gap records remain unresolved. No wildcard `*` target-selector syntax is asserted: the comparison is a broader slash-delimited regex selector.

No `unsafe` code or contract changed. The response candidate/order path is indirectly connected to `modsec::variables::collection_indices` and its `modsec_header_indices` FFI call/native helper, which already supplies collection ordering to plural metadata consumers. Current-head per-object §6.4 evidence is required for that affected path; earlier PR #923 reports #7777648362 and #7777719350 are inventory/evidence for earlier revisions only, not clearance for this head.

## Public-source reconciliation and endpoint remeasurement (2026-12-17)

The originating public fixture is on PR **#923**, comment **#7780760202** (not a comment on this PR). Its complete transcription and applications are retained at `verification/gaps/evidence/T1923/original-public-repro.md`: two original configurations (35 label rules; 9 count rules), 12 ordered TSV transactions, observer clients, comparator, and historical observations. PR #962 comment **#7794442487** names that provenance and reports a participating measurement on exact `ed12e3fdc1923a15baa2013c55ebfb7e0f4491f4`, dated 2026-12-17. Both clients used the same physical config/TSV/key files, 12 transactions per configuration, unmodified installed ModSecurity v3.0.17, and the public comparator's ordered MSG/TX records (no normalization of values, names, messages, tags, or ordering).

That report measures 36/36 equal label snapshots (2,997 MSG/TX records) and 36/36 equal count snapshots (2,916 records). It checked all ten originally reported label-differing snapshots individually: the former `X-Note=lychee`/`quince` and `X-Basket=nectarine`/`kumquat` retained-logdata differences now show the native value on both clients; corresponding TX readback remains `lychee` or `nectarine`. Literal `X-Basket` control remains `kumquat`; wildcard/anchored-name is `nectarine`; empty is present and distinct from missing; delayed phase 1 and fresh transactions do not inherit selector values. IDs, message text, tags, TX records, and order agreed in this measured scope. Four additional transactions (12 snapshots per configuration) cover triple duplicates, reverse order, single, and fresh controls; both engines agreed. These are synthetic fruit-label endpoint observations, not proof this PR caused all measured count results or that the original private binary fixture was rerun.

Counts are separate from the logdata fix. The measurement checked each of the 20 original count-differing snapshots; phase totals for attached total/literal/anchored-name selectors were original `3/0/0`, positive `2/1/1`, negative `2/1/1`, duplicate `3/2/2`, empty `2/1/1`; missing/fresh and delayed phase 1 were `0/0/0`. Triple controls were `4/3/3`; single was `2/1/1`. The report says count logs and TX match the public original native description on this endpoint, but expressly does **not** attribute that count alignment to this PR. Count/count-name scope remains separately unresolved; this record does not close that Gap or claim blanket Gap closure.

The independent Safety report is PR #962 comment **#7794538025**, also on exact `ed12e3f…`. It inventories the typed CXX declaration/transport, native `header_indices`, and affected safe projections, with bounded ordinary safe-consumer evidence and explicit untested exception/failure, platform, and exhaustive-lifetime conditions. It is evidence, not blanket §6.4 clearance. Integrated parent `8b9b4ec8f10e32ef3632894ed027073204df4603` already contains merged #1017's typed CXX route; the task comparison base is `e2ffdc5000108ad951f5d5de7d3b9c5760877522`. This PR neither reintroduces the old raw ABI nor changes the imported bridge. The distinct case-variant predicate remains unresolved (five reconstructed snapshots in the earlier paired matrix); it is not resolved by this original-fixture endpoint's 36/36 result.

Sources: public #923 comment #7780760202; PR #962 comments #7794442487 and #7794538025. #7794442487 links immutable artifact `454c1db7-c0d7-46e2-9db2-2916a4338972`; its report contains provenance, commands, observations, and limits. Participating measurement is not independent mainline verification, a safety waiver, or closure of separate count/case Gaps.
