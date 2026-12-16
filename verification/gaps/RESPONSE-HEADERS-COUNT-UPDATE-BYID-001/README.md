# RESPONSE-HEADERS-COUNT-UPDATE-BYID-001: native paired evidence

## Provenance and commands

Gap found at Rust base `0a4edc479a111fee9bc0b127197811b139048082` (public #886 / #7767060142). The public v3.0.17 measurement was made by participating native Designer agent-4191; it is author-side design evidence, not independent verification or a Safety report. It used unmodified locally installed ModSecurity v3.0.17 and real public C++ API clients. Evidence artifacts: native fixture/results `651b8365-3cf8-47ea-89c6-d1fd1b15ed4d` (SHA-256 `82e7972b02ac32dfd6581b133de90c58498e9d3d75925a7460898fcfcb92751c`), supplemental native ordering run `27b0c56b-d58e-434b-8962-6870f70941fb` (SHA-256 `22aff0439d20df3bde40b2fc675892cb179fa1d438d830cec71bbc51bac5220c`), and paired source/raw dossier `372cfbf9-6576-4469-9171-83adf8dee9e2` (SHA-256 `0454a87647bae66663d6d82d164465b6e7fbaff06bc7965540d21dd9ae6d0dda`). All test values are synthetic fruit labels; no traffic, policies, interventions, security tests, instrumentation, or network were used.

Reference environment: Linux x86_64, g++ 14.2.0, pkg-config/runtime `ModSecurity v3.0.17` at `/usr/local`; official source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. The allowlisted environment details and source/version checks are retained in the cited artifacts. Rust comparison used exact physical fixture path with separate locked `/tmp/count-pair/target-before` and `/tmp/count-pair/target-after` directories, `cargo build -p modsec --lib --locked --offline`, and public API clients compiled with `rustc --edition=2024`. This behavioral measurement is separate from the acceptance checks recorded in the PR.

Native reproduction command: `bash /tmp/native-count/reproduce.sh` after unpacking the native artifact; principal case `./client /tmp/native-count/added_total.conf`. Rust paired command: `bash reproduce-rust.sh /workspace [scratch-directory]`; the resulting public-client invocation is `/tmp/count-pair/client-{before,after} /tmp/native-count/added_total.conf`. The native executable and complete author-side source are in the cited artifact, not committed here. The exact shared rule input is `added_total.conf`; full raw native and Rust-after client observations are `native-added-total.raw` and `rust-after-added-total.raw`.

The fixture uses rule 996001 (`RESPONSE_HEADERS:X-Apple @streq 3`, phase 3, pass/log, synthetic TX increment and matched-variable metadata), adds `&RESPONSE_HEADERS` with `SecRuleUpdateTargetById`, then reads the TX counter and total count/protocol/status in downstream rules 996002 and 996003. Native public host call order is connection, URI `/fruit` GET HTTP/1.1, request headers/body, attach response headers, response headers `(200, HTTP/1.1)`, response body, logging. Each ruleset is loaded once and reused for eight fresh transactions, varying attached header count 0/1/3/4 and original Apple value plum/3. Headers are synthetic and added in order X-Apple, X-Pear, X-Plum, X-Peach; response attachment happens after request processing. No real protocol traffic was created.

## Observed result (native and Rust-after ordered readbacks agree)

| Attached count | Original Apple | Existing named target | Added total target | Rule 996001 effect count | Retained match name |
|---:|---|---|---|---:|---|
| 0 | absent | miss | matches `0` | 0 | — |
| 1 | plum | miss | misses `1` | 0 | — |
| 1 | `3` | matches | misses `1` | 1 | `RESPONSE_HEADERS:X-Apple` |
| 3 | plum | miss | matches `3` | 1 | `RESPONSE_HEADERS` |
| 3 | `3` | matches | matches | 2 | `RESPONSE_HEADERS` |
| 4 | plum | miss | misses `4` | 0 | — |
| 4 | `3` | matches | misses `4` | 1 | `RESPONSE_HEADERS:X-Apple` |

This establishes an OR over candidates, not conjunction: independently matching original and added candidates both execute the target's counter action, while a single rule message/callback is retained with the last matching candidate's metadata. The added value is the total number of attached entries, not number of `X-Apple` entries. The downstream `pear` rule sees final TX effects and `apple` reads total count, response protocol and status: e.g. three headers yields total `3`, protocol `HTTP/1.1`, status `200`; these downstream rules run at phase 3 after response headers are attached. Native phases show the rule's record only at response-header processing; no early preloaded behavior is claimed. The transaction outputs are fresh and independent.

Additional native paired runs in the source artifact distinguish order and duplicates: duplicate count additions both match and run actions; original named target plus two identical count additions produces three effects when the original and both additions match. For distinct appended targets, `&RESPONSE_HEADERS|RESPONSE_HEADERS:X-Pear` retains Pear metadata and reverse declaration order retains total-count metadata. Added-target declaration order is observable, with original target evaluated before additions. Adjacent setvar traces establish per-candidate action effects; native public callbacks and ordered rule readbacks establish one retained message with last-match context. Rust-after matched these native traces. These statements are limited to the tested rules/operators and inputs.

## Errors and unsupported scope

Native and Rust preserve typed load rejection for additions of both `RESPONSE_HEADERS_COUNT` and `&RESPONSE_HEADERS_COUNT` (Rust `LoadErrorKind::Syntax`); no transaction is run for rejected rules. Both accept direct `&RESPONSE_HEADERS`. Native accepts more combinations than this bounded Rust change: added keyed response-header targets, original count/keyed-count targets, duplicate count extension in the original target, whole-collection unions, and some mixed order forms remain unsupported in Rust and are explicitly not compatibility successes. Exact native error prose is not asserted. No claim is made for ByMsg, chains, preloaded target timing, repeated phase calls, audit sinks, extensions, arbitrary operators/maps, or host singular-getter parity. Full details are in the artifact report; these remaining gaps stay open.

Independent native confirmation and per-object §6.4 evidence remain required; this report records measured evidence, not proof of complete compatibility or memory safety.
