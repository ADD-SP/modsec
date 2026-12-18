# TERMINAL-REVISION-001: bare revision owns terminal physical framing

- **Category:** semantic difference.
- **Status:** implementation available; independent verification and closure pending. This record remains open.
- **Task:** T-2919; original report: T-2914, PR #1402.
- **Discovery revision:** `e004aee19701ef9de863d23c588474fc4e8ffa43`.
- **Scope:** `SecRule` / `SecAction` with a final unquoted `rev:` action at physical EOF, including EOF without newline, LF, CRLF, trailing blank endings and horizontal padding. Single-quoted revision backslashes are also retained literally.
- **Original evidence:** artifact `a1b0ada6-be17-4996-9762-aac41d7ceb9a`, SHA-256 `863894a979be6ad63b82a030162c7f523c480df274f83820395ea7ac4a8b7b07`. Exact reported rule and original transaction are retained in `terminal-revision-001/original.conf` and `original.json`.

## Counterexample, expected and actual

```apache
SecRuleEngine On
SecRule RULE:rev "@streq orchard-r8" "id:291412,phase:1,pass,log,msg:direct-rev,rev:orchard-r8"
```

With final LF, pristine v3.0.17's candidate is `orchard-r8"\n`, not
`orchard-r8`; therefore the rule does not match. Baseline Rust removed the
outer quote and LF and incorrectly matched. The single-quoted derivative
`rev:'orchard-r8'` matches on both engines. This is revision metadata parsing,
not an operator, variable lookup, macro expansion or transaction-state defect.

## Root cause and repair

Released `src/parser/seclang-scanner.ll:469,582-583` defines Rev operands using
`FREE_TEXT_QUOTE_COMMA` (`[^,\\']+`): comma and apostrophe terminate the token;
the outer double quote, padding and physical line endings do not. `Rev::init`
and `Rev::evaluate` (`src/actions/rev.cc`) retain that payload literally as
`m_rev`. No instrumentation was used. Rust previously parsed the outer action
string first and lost its physical framing before compiling the revision.

The generated PEG action grammar now recognizes a terminal bare Rev operand.
The loader uses its existing physical-source EOF envelope and restores the
owned quote/padding/endings as a single literal argument before normal action
compilation, for both declarations. A Rev-specific single-quoted PEG production
preserves a trailing backslash without generic escaped-quote interpretation.
No production rule IDs, fixture names or expected values are recognized.

## Reproduction and paired evidence

Run from a checkout with the installed pristine native v3.0.17 and pinned offline
Cargo cache:

```sh
bash verification/gaps/terminal-revision-001/reproduce.sh /tmp/rev-paired
CARGO_NET_OFFLINE=true cargo test --locked -p modsec --test message_logging terminal_revision
```

The temporary public-API Rust example is removed by a trap; run in a disposable
checkout. Native uses `RulesSet::load` and `Transaction::processRequestHeaders`,
Rust uses `Engine::load`, labels and `process_request_headers`; both retain
message revision bytes as hex. Native stage success `1` maps to Rust
`Ok(Continue)` (no disruptive actions). Diagnostic wording is not compared.

Fresh evidence: artifact `6f8c2dd4-0be6-4c17-b32c-610177093756`
(`T2919-terminal-revision-paired-evidence.tar.gz`, SHA-256
`9d2a8c1c70e2fb705ca52b77b29b80383aa35d08031b01ba0bc9539b8d26af8b`).
It contains exact inputs, clients, commands, raw accepted/rejected observations,
baseline and fixed output, versions, native runtime identity/linkage and archive
hash. Native public runtime identifies v3.0.17; source archive hash is the
mission's pinned `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
The fixture matrix has 72 pairs: two declarations × 12 forms × three endings.
Forms include bare/quoted/comma-delimited Rev, unrelated `ver`, whitespace,
literal backslash, macro-looking bytes, empty bare tail and two rejecting
controls. All 72 match known-answer acceptance, header completion and retained
revision bytes on fixed integrated `a9105cefdc434965bd48be86a65d46004b1429ca`;
42 differ on baseline `e004aee19701ef9de863d23c588474fc4e8ffa43`.
The checker actually detects corrupted message bytes and a missing row; both
public clients also fail a missing-file control. Initial checker fault mutation
only changed an unexamined label line; this was corrected to mutate message
bytes before the evidence run. There are no silent skips or random counts.

## Permanent regression and checks

`crates/modsec/tests/message_logging/terminal_revision.rs` is grouped into the
existing `message_logging` target. It checks literal metadata, rule-label and
message agreement, matching/nonmatching GET/POST/GET transactions, own `RULE:rev`
subject discrimination, quoted/comma-delimited controls, repeated revision
precedence, physical endings/padding and malformed action rejection.

Separate checks on integrated `a9105cefdc434965bd48be86a65d46004b1429ca`:

| Command (all Cargo commands offline and locked) | Outcome / evidence |
| --- | --- |
| `cargo build --locked -p modsec --lib` | Pass in `clean=true` scratch container without preheat/shared sccache; log artifact `3b4e9379-1759-46c3-a810-b44b71e647b1` |
| `cargo test --locked -p modsec --test message_logging --test rule_origin` | Pass; job `job-0000000000005062`, artifact `8d2d5314-ab70-4b6f-a703-0e0ea97f9983` |
| `cargo test --workspace --locked` | Pass, includes §2.1; artifact `57a73763-7ef1-47b8-a304-c9ba672f3ac0` |
| `cargo clippy --locked -p modsec --all-targets -- -D warnings` | Pass; artifact `c7d2fb54-b7a7-4c07-afd5-d29f56b6c569` |
| `cargo +nightly fmt --all -- --check` | Pass; artifact `6cfe3705-3a38-4ec5-8129-8bc07e10348f` |

The first affected-suite command named removed target `memory_include` and ran
no tests; corrected to current shared targets above. The first clean offline
attempt lacked cached `json-event-parser` index metadata; copied the existing
local Cargo registry cache and reran successfully without network, preheating or
shared sccache. No `Cargo.lock` or dependency changes; §6.2 new-version age checks
are not applicable. Checks on earlier implementation SHA remain separate, not
substitutes for integrated results.

## Safety scope and limits

All production edits are safe Rust PEG/string framing; no FFI, unsafe block,
unsafe function, unsafe impl, pointer, ownership or thread contract changes.
Independent Safety must assess indirect consumers as well: changed `RULE:rev`
bytes can flow to `modsec::detector::detect_sqli`, `detect_xss` and
`modsec::geo::GeoDatabase::lookup`. They still receive ordinary bounded borrowed
slices. `GeoDatabase::open`, its `Drop::drop`, and `unsafe impl Send/Sync` have
unchanged paths/ownership/locking. This is an implementer scope assessment, not
an independent safety conclusion or waiver.

No full compatibility or §2.2 transition claim. Cross-declaration consumption
by the native free-text scanner, comma/apostrophe interactions outside this
terminal envelope, nonterminal whitespace, arbitrary quoted escape combinations,
other metadata actions, all include hierarchies, all phases and complete audit
log equivalence are outside this bounded repair. Original full-report evidence
is retained. Related older records `RULE-REV-SUBJECT-001.md` and
`RULE-REV-SETVAR-001.md` concern consumers and do not establish terminal parsing
parity. This record cannot close until independent verification and applicable
integration checks establish the fixed scope; remaining broader scanner work
must remain traceable.
