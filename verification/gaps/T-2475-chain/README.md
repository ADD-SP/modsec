# GAP-T2475: ordinary request-header chain singular TX effects

- Category: semantic difference.
- Status: implemented; independent review, integrated verification and closure pending.
- Discovered/tested baseline: `0b3f086930d544821b1391e8b4a2c5b409ed50e8`.
- Public source: PR #1162 comment #7815137399; this is not attributed as a
  regression introduced by #1162 (no earlier revision was executed).
- Input/minimization: `rules.conf` is the exact reduced public chain plus a
  phase-5 readback. `native.cpp` and permanent Rust grouped regression
  `request_count::headers::ordinary_header_chain_tx_readback_preserves_candidate_pairs`
  retain the identical ordered synthetic input rows and public-API lifecycle.
- Expected: native `native.stdout`; actual before: `rust-before.raw` (original
  seven-row reduced fixture, prior to adding the final empty-value boundary row).
  On row 0 phase 2/5, native singular pair is LiMe / x-fruit-rambutan; Rust
  originally wrote MaNgO / X-Fruit-Rambutan. Plural pairs and immediate logs agree.
- Root cause: chain TX effects fell back to the singular first-match context.
  The existing chain-header dispatch guard's `get(..17)` / `[..16]` comparison
  does not recognize the 15-byte REQUEST_HEADERS family followed by `:`.
  Rather than broadening that legacy guard across unmeasured keyed/multiMatch
  routes, the fix recognizes ordinary positive single-pattern header starters.
  It uses existing successful physical candidate pairs for TX writes, keeping a
  separate plural collection snapshot. It does not mutate terminal match/capture
  context or immediate log projection. No fruit labels/IDs are recognized in code.
- AFTER: `rust-after.raw` matches both native fixture streams exactly in the
  permanent assertions. `variant.conf` changes fruit, IDs, operator to @contains m,
  and adds t:lowercase. Eight fresh transactions per fixture cover repeated
  mixed/identical spelling, reversed order, no-hit value-only decoy, single hit,
  empty headers, failing chain tail (effects survive), empty/nonmatching values.
  Same ruleset reused; fresh transaction state does not leak.

## Commands and reproduction

Run from repository root, with inherited Cargo settings:

```sh
g++ -std=c++17 verification/gaps/T-2475-chain/native.cpp -o /tmp/t2475-native $(pkg-config --cflags --libs modsecurity)
/tmp/t2475-native verification/gaps/T-2475-chain/rules.conf > /tmp/native.stdout 2>/tmp/native.stderr
/tmp/t2475-native verification/gaps/T-2475-chain/variant.conf variant > /tmp/native-variant.stdout 2>/tmp/native-variant.stderr
diff -u verification/gaps/T-2475-chain/native.stdout /tmp/native.stdout
diff -u verification/gaps/T-2475-chain/native-variant.stdout /tmp/native-variant.stdout
cargo test -p modsec --test request_count --locked ordinary_header_chain -- --nocapture
```

The C++ adapter loads unmodified installed v3.0.17 and reads public
`m_rulesMessages` incrementally after every phase. Rust uses Engine.load,
RuleSet.transaction and public phase methods/messages. Native successful returns
are not equated to Rust's API return representation. No instrumentation or native
production dependency. Native fallback server logs remain raw in stderr;
assertions compare complete public message logdata, not truncated server formatting.
OBS normalization only adds deterministic row, processing phase and rule ID and
retains data bytes/order. No random IDs/times enter OBS. Error streams are separate.
`environment.txt` records toolchain, dependency/library hashes, release tar hash,
flags and linkage. The native consumer uses the installed public message and rule declarations.

## Limits on error-path evidence

Exploratory loader/error controls were excluded. No samples or traces from those
controls are included in this ordinary-only handoff. No native error-path
compatibility conclusion is made. Existing public Rust runtime-error regressions
were run separately as recorded below.

## Impact and limits

Only safe Rust chain-starter TX effect dispatch changes. No dependencies, public
API, parser/selector-loading or FFI contract changes. Indirect §6.4 object:
`modsec::header_bridge::ffi::header_indices` (CXX foreign declaration), via
variables/header projection and plural_metadata_match. Driver notified for
independent per-object Safety evidence; ordinary tests do not replace it.

These are finite ordinary offline benign synthetic pass/log examples, with no
traffic or security testing. No general proof, full official/CRS/random campaign,
audit/debug-sink equality, arbitrary bytes/scale, concurrency/lifecycle schedule,
multiMatch starter, plural selector loading, keyed/union/negated header-chain
semantics, or other header-chain positions is claimed. Only ordinary positive fixtures enter successful comparison totals. Independent verification is needed
before closing the primary gap.

## Local checks before publication

Source revision `1c16a4a382fa431c2b7164d058661a163e45e4ba`, inherited
Linux GNU Cargo configuration and lockfile:

- `cargo test -p modsec --test request_count --locked`: 164 passed, none filtered;
  includes existing #1162 non-chain/plural retention controls and new chain test.
- `cargo test -p modsec --lib --locked`: 290 passed, including state/action error
  propagation and header-bridge decoding regressions.
- `cargo test -p modsec --test phase1 --locked`: 103 passed, including original
  GET/POST-403/GET §2.1, transformation normal/boundary/error cases, and typed
  validation errors.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.
- Final single-test public readback rerun passed; raw `rust-after.raw` retained.

These are author-side checks, not independent/Safety/clean-container evidence.
Publication and clean-container build were blocked by task checkpoint capture
rejecting the local rewritten unpublished history. No PR or review request was
issued against the obsolete private checkpoint. The sanitized ordinary-only patch
was retained for authorized recovery; no unsupported native-error sample is in
this published-candidate tree/history.

## Clean delivery: T-2478

The ordinary-only no-history archive
`8585f486-6888-49f9-8bde-0f5558c5b03e` was verified with SHA-256
`2a33987012fede9781a1bf6f7912fa7f7280fd0ea441419a9faa10e8befb6e54`.
All entries were checked as relative regular files/directories without links or
parent traversal. Only its ordinary implementation/test delta against authorized
public base `0b3f086930d544821b1391e8b4a2c5b409ed50e8` was reapplied to
`2fd2c2a9a1ed13f29bde14ee0e4a3e6a0136b1db`. No history was imported.
Intervening main behavior, including #1185 plural selector loading, is retained.
The fixture directory and gap ID remain stable to preserve existing evidence
references. The preceding local-check section is historical author evidence,
not evidence for the replacement head. Native ordinary positive results are
reused; no excluded native error cases are imported or pursued.

## Integrated A2 port (T-2478)

Integrated actual main `1aecb789e298e4276db34a365a5c678b9045542d` using
Swarm merge_base. The merge was conflict-free. Net feature production delta
remains the same 23 safe Rust lines; no obsolete ordering bridge is restored.
`variables::collection_indices` now delegates to `collection_order::indices`.
Both candidate header projection and `evaluate::plural_metadata_match` consume
that shared safe Rust policy. Physical candidate replay is not reordered again.
The adjacent bare ARGS_NAMES replay/identity code remains unchanged.

New grouped Rust-only overlap control
`request_count::headers::ordinary_header_chain_does_not_leak_into_bare_argument_names`
checks reversed repeated fruit values followed by bare argument-name assignment
and phase-2 readback. It asserts the last successful physical header value and
independent singular/plural argument identities. This is an ordinary regression,
not newly measured native behavior. Its first draft omitted the SecAction message
needed for a retained record; adding that message corrected the test fixture.
Both chain tests then passed. Original native positive streams are reused as
previously disclosed; no native rerun, error case or instrumentation was added.

### Updated direct and indirect §6.4 inventory

- Direct feature code: `modsec::evaluate::request_headers` assignment scheduling;
  safe Rust only, no unsafe function, block, impl or foreign declaration changed.
- Ordering consumers: `modsec::variables::{headers,header_names,header_indices,
  collection_indices}`, `modsec::evaluate::plural_metadata_match`, and
  `modsec::collection_order::indices`. The integrated ordering implementation is
  safe Rust. Former `header_bridge::ffi::header_indices`, generated CXX route,
  header_index_order.cpp/.h and CXX build dependencies are removed on actual
  main and absent here. Historical insufficient CXX reports apply to historical
  heads only, not to a reachable object on this head.
- Conservative downstream input inventory: later rules can consume changed TX
  singular readback. Consequently detector safe wrappers
  `modsec::detector::{detect_sqli,detect_xss}` and their existing foreign boundary
  may receive different ordinary bytes from later rules, despite no detector
  code, contract or candidate order being changed. This is an applicability alert,
  not a detector behavior or safety conclusion. No such QA was performed in this
  assignment. Driver must arrange any applicable independent exact-head Safety;
  neither author tests nor prior ordering evidence substitute for it.
- No new unsafe impl or unsafe caller obligation is introduced. No blanket
  disposition of unrelated project FFI is asserted. Independent Safety scope
  assessment must resolve the conservative downstream inventory before merge.

On integrated source before the added overlap control:
`cargo test -p modsec --test request_count --test request_fields --lib --locked`
passed (312 library, 164 request_count, 156 request_fields tests, zero filtered in
each full target). Final exact-head checks are recorded separately in PR #1191.
The gap remains open pending independent/integrated verification. The retained
feature scope and all previously stated omissions remain unchanged.

## Current-main interaction reconciliation

Swarm `merge_base` integrated actual main
`c36e0e3a7d6680c9916d214c05e79e151212fe69` without conflicts. This includes
#1235 TX display-name preservation and #1236 standalone header capture pairing.
The retained feature delta is still the same safe Rust scheduling change; no
adjacent production code was replaced and no ordering bridge was restored.

Grouped Rust-only control
`headers::ordinary_header_chain_mixed_tx_label_and_adjacent_capture_remain_independent`
loads the exact checked-in `rules.conf`, changing only assignment spelling from
`tx.chain=` to `tx.ChAiN=`. It appends a standalone capturing header selector,
phase-2 pattern/literal TX projections and phase-5 capture readback. Repeated
headers in both orders, singleton, unrelated header and empty header inputs test
that chain singular/plural retained pairs coexist with standalone last-candidate
capture pairing. Pattern TX readback preserves `ChAiN`; literal readback reports
query spelling `CHAIN`; lower-case macros still resolve the stored composite.
These assertions passed on integrated source. This is ordinary Rust regression
coverage, not new native compatibility evidence. Existing benign native streams
remain the disclosed reference for the original two fixtures.

Exact public client reproduction (repository root, locked dependencies):

```sh
cargo test -p modsec --test request_count --locked headers::ordinary_header_chain_mixed_tx_label_and_adjacent_capture_remain_independent -- --exact --nocapture
cargo test -p modsec --test request_count --locked headers::ordinary_header_chain_tx_readback_preserves_candidate_pairs -- --exact --nocapture
```

Both clients are permanent grouped tests and use only Engine.load, borrowed
Request/Header inputs and public transaction phase/message APIs. Original row 0
remains ordered `X-Fruit-Rambutan: MaNgO`, `x-fruit-rambutan: LiMe`, GET.
The exact original producer is rule 947304, continuation REQUEST_METHOD GET,
`tx.chain` assignment of all four matched fields, and phase-2/5 rules 947310/947311.
Its retained value is
`LiMe|REQUEST_HEADERS:x-fruit-rambutan|MaNgO|REQUEST_HEADERS:X-Fruit-Rambutan`;
immediate phase-1 data begins `GET|REQUEST_METHOD`, not the stored header pair.

### Current §6.4 applicability

Direct feature object: safe `modsec::evaluate::request_headers`. Safe indirect
ordering objects remain `variables::{headers,header_names,header_indices,
collection_indices}`, `evaluate::plural_metadata_match`, `collection_order::indices`.
New main's adjacent safe TX storage/display and header capture code is preserved.
No unsafe declaration, contract, impl, dependency or ownership obligation changes
in this reconciliation. CXX ordering is absent. Conservative downstream objects
remain individually `modsec::detector::detect_sqli`,
`modsec::detector::modsec_detect_sqli`, `modsec::detector::detect_xss`, and
`modsec::detector::modsec_detect_xss`. No detector QA was performed by the author.
Fresh independent per-object evidence on the new full published head is required;
old positive supplement and earlier insufficient reports remain historical, with
no transferred disposition or waiver. Driver is alerted on publication. The gap
remains open pending independent integrated confirmation; all previous scope
omissions remain in force.
