# T-1616 native SecAction measurement (participating designer)

## Subject, source, scope
Fresh local measurement of installed, unchanged ModSecurity v3.0.17 via C++ public APIs, 2026-12-16. Native runtime whoAmI and pkg-config both report 3.0.17; ldd resolves /usr/local/lib/libmodsecurity.so.3. Supplied upstream archive checksum is f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50 (measured in environment.txt). Compiler g++ 14.2.0, C++17, -Wall -Wextra -Werror, pkg-config flags. Optional components, library and input hashes, OS, environment and license/source/advisory records accompany this report.

This is native measurement for the active author, NOT an independent Rust verification, implementation, review or Gap closure. No Rust build, test, Clippy or formatting was run. No repository files, upstream sources or libraries were modified. No instrumentation, intervention handling, filtering, network traffic, live data or security tests. All transactions and labels are synthetic fruit examples.

## Reproduction
Extract the archive into /tmp, producing /tmp/secaction-native.
Run:
    cd /tmp/secaction-native
    ./run.sh
    python3 assert_native.py
Inputs are fixtures/*.conf and transactions.tsv. The latter contains GET, POST, PATCH, GET, each /quince and HTTP version 1.1. Each loader loads one shared physical config once, reuses its ruleset and creates four fresh transactions in that sequence. No headers/body/response are supplied. A loopback tuple is passed as transaction metadata to processConnection; no socket is opened. processURI receives URI, method, version in that order. Fixture 15 emits only on PATCH, confirming adapter method order.

Two newly built executable C++ consumers are provided: raw-client reads the physical config and calls RulesSet::load; file-client is compiled from the same source with -DLOAD_FILE and calls RulesSet::loadFromUri. These are loader cross-checks, NOT independent implementations. Both read the identical physical transactions.tsv. client.cpp, run.sh and exact inputs are retained; regenerating inputs is unnecessary. generate.py plus extend.py reproduce those files if wanted.

run.sh builds each executable separately and saves every stdout and stderr under raw/. Successful projections are byte-identical between the loaders. For rejected inputs only negative admission is compared because parser file references necessarily differ; full diagnostics from both loaders remain unmodified. Native stdout prints ordered public m_rulesMessages entries using m_rule.m_ruleId, m_message, m_data, load result, phase results and counts. It does not infer IDs from private state. Stderr preserves native default error logs, including nondeterministic IDs and file names; no whole-error-log equality is asserted.

## Actual results and discriminators
22 distinct configs x 2 loader consumers, all executions complete. Per consumer 19 configs accepted, three rejected; 76 fresh phase-1 transactions, hence 152 total. Every executed connection/URI/phase-1 return is 1. Four transactions per accepted config have the same ordered event projection, except method control 15 which emits only on PATCH. Exact assertions in assert_native.py passed.

Public original: #834 comment 7760511223, based on Rust integration ac35ad21044ce34e6eaf945fe1365f614c3c94bb and preceding integration 65310a061e80f20764306c8ecbebabd32e7762ae. That public report identifies nine preexisting accepted SecAction mismatches. This study reread that public evidence and preserved its THREE exact minimized rule inputs in fixtures 01/02/03. The new broader literal-update matrix 14 uses static fruit update labels rather than method interpolation; it is a new discriminating variant, not a claim to rerun all 43 original inputs or their exact transactions.

* 01-absent-update.conf: load_raw=1; every transaction retains 89440|quince-late|. An absent declared msg plus update DOES create the native event.
* 02-declared-copy.conf: load_raw=3; every transaction retains, in order:
  89441|quince-solid|kept=[]
  89442|picked-present|picked=[]
  89443|picked-empty|
  Ordinary downstream count and empty-value rules establish present-empty TX.picked; the declared nonempty SecAction event label is not its RULE:msg readback.
* 03-present-empty.conf: load_raw=2; every transaction has zero retained events. Fixture 11 adds ordinary witnesses: 89445 seed-present, 89446 seed-empty, 89447 fruit-control; 89444 remains omitted. This is a PRESENT-empty seed, not a missing-TX claim.
* 06 declared repeated updates: original quince-solid label survives first/last updates, picked remains present-empty. 08 absent declaration repeated updates: last update quince-last is the retained label; picked remains present-empty.
* 07/10 explicit nolog suppress the SecAction event but preserve downstream present-empty picked witnesses.
* Eight fixture-14 matrix members include a pre-declaration update plus middle and last updates, declared literal/absent/present-empty-template/nonempty-template, log/nolog. All accept with load_raw=6. All emit seed-present, seed-empty, picked-present/picked=[], picked-empty witnesses. With log, the SecAction label is respectively quince-gold / quince-last / omitted / quince. With nolog the SecAction event is always omitted, while the four witnesses remain. Nonempty TX.fruit template affects event label but does NOT make SecAction RULE:msg readback nonempty.
* 12 SecRule control: declared quince-solid survives updates and copies quince-solid into picked, retaining 89600|quince-solid|kept=[quince-solid] and 89601|picked-present|picked=[quince-solid]. No empty witness. This protects the distinction from previously solved SecRule behavior; no SecRule correction is requested.
* 04 no declaration/no update: no primary event, but picked present-empty witnesses remain.
* Error/boundary 05 and 09 literal-empty declarations reject load_raw=-1, unexpected comma; 13 malformed phase rejects load_raw=-1. No transactions are run after rejection. These are controls, not a new literal-admission task.

## §5.5 evidence and classification
Keep three observable residual categories linked to the public origin: (A) absent declaration/event creation after update; (B) ordinary declared SecAction RULE:msg TX copy versus retained label, including update priority; (C) present-empty declared template/event omission. All exact minima, related matrix inputs and raw outcomes are preserved. These are NOT claims of three independent implementation roots. Author should combine/split permanent Gap entries only after establishing actual common causes; no implementation diagnosis or close decision is made here.

Rust observations in the assignment/public original remain attributed to that original experiment; no current Rust result is manufactured. The author must run its public Rust consumer on these same physical configs/transaction inputs, retain exact current SHA, use a distinct CARGO_TARGET_DIR per revision and verify binary identity, preserve normal/boundary/error permanent tests, integrate the evidence into the bilingual repository Gap ledger, and arrange required independent review/verification. This native report alone cannot close the gap.

## Checks, origin, limitations
Build: both C++ clients compiled successfully, run.sh final exit 0. Execution: all 44 final client invocations succeeded (rejection is reported as data). Assertions: python3 assert_native.py exit 0. Rust build/tests/Clippy/fmt: not run, outside assignment. Coverage/random/official inventory/CRS/performance/unsafe acceptance: not claimed.

Initial development run stopped at comparing parser errors for literal-empty input: raw loader's missing-reference marker differs from file loader's filename. Corrected runner compares rejection admission, retains both raw diagnostics, and reran the complete matrix successfully. Initial unredirected default log output was noisy; final runner retains it in per-command stderr files. Missing top-level config.h was corrected to src/config.h for optional component capture.

Local upstream LICENSE is Apache-2.0; supplied archive, installed library identity, SECURITY.md and published GHSA/CVE fix entries in local CHANGES were checked and recorded. This is a local-source advisory check, NOT an exhaustive current advisory-service clearance. No dependency or Cargo.lock changes, no Rust release-age admission. cargo audit/deny optional, not run.

Only phase-1 pass/log or nolog fruit-label behavior, loader admission, public retained messages and ordinary TX witnesses are measured. No full audit/error-log equivalence, response/body/logging phases, missing-TX correction #831, disruption, persistence, concurrency, broad syntax or security properties are claimed. No random count. Results establish only these actual native outcomes on this installed v3.0.17.

## T-1637 event-selection follow-up

Author evidence for the fixed event-selection scope is recorded in [T1637/REPORT.en.md](T1637/REPORT.en.md) and [T1637/REPORT.zh.md](T1637/REPORT.zh.md), with shared fixtures, public client sources, before/after runs and raw evidence in [T1637/](T1637/). This supplements rather than erases the original native measurement. Declared SecAction literal/nonempty macro retention and distinct present-empty omission are implemented; SecRule empty-label retention remains distinct. #845 `RULE:msg` metadata/TX expansion is separate. PR #864's narrow action-update logging comparison and limitations are documented in the reports; the exact post-fix paired run matched the measured retained-event projections for these fixtures. Author evidence is not independent verification or Gap closure.

## T-1699 missing-TX follow-up

The six-first shared-matrix study and corrected author-side pairing are retained in [`pair1699/REPORT.en.md`](pair1699/REPORT.en.md) / [`pair1699/REPORT.zh.md`](pair1699/REPORT.zh.md), with source-only inputs, both unchanged native and Rust clients, exact commands, per-revision outputs and normalized records under [`pair1699/evidence/`](pair1699/evidence/). On corrected checkpoint `ac74f74f78a5bd4de095d31cc8f9892cebbfdd24`, six genuinely absent-TX cases now omit the empty declared SecAction event while preserving action effects and later TX readbacks. This differs from the prior present-empty-only test and from general empty message handling. On the shared 228-config matrix, first-call retained records and TX readbacks match native for 132/192 accepted configs (36 inputs explicitly reject on both); the 60 remaining differences, including separate RULE:id readback/data and repeated-call behavior, remain open and are not silently conflated with this repair. Author evidence is not independent verification or Gap closure.

A conflicting existing Rust case initially expected an empty SecAction message from missing `ARGS:fruit`. We compared that exact synthetic phase-1 case against unchanged native v3.0.17 before adjusting coverage: native omits the event, while a nonempty-prefix control retains `fruit=`. The original logdata/TX-readback control now keeps its empty logdata assertions through a prefixed message; an explicit event-omission regression covers the empty ARGS event and preserves its ordinary TX side effect. See `pair1699/evidence/args-control-*` and the bilingual reports.
