# T-1846 participating native measurement (not independent verification)

2026-12-16; agent-4410. Unchanged installed public v3.0.17 C++ API.
Only offline synthetic /apple URI GET 1.1 and plain fruit labels. No production use,
traffic, interventions, instrumentation, repository edits, or security testing.
Primary checkout d746803ea779b3503869b239931d71dc2930ff32 was not modified.
Native build --prefix=/usr/local --disable-static; archive and runtime checksums
and optional components are in environment.txt. pkg-config module is modsecurity
(not libmodsecurity). Apache-2.0 source license and locally published changelog
CVE references were checked read-only; this is not an exhaustive/current online
advisory assessment, nor dependency admission. No Rust dependencies changed.

## Reproduce
From this directory in the reference image, run:
  ./reproduce.sh
  python3 check.py
The script recompiles the checked-in client against the installed `pkg-config modsecurity`; checksums for exact configs and raw outputs are in SHA256SUMS.
Build command is in reproduce.sh and build.log is retained separately (success,
empty diagnostics); check controls pass in checks.txt. No Rust build, test,
Clippy or formatting command was run: native-only assignment.

Executable C++ client and client.cpp are included. Each exact *.conf is read from
its physical path, e.g.
  /tmp/fruit-measure/client /tmp/fruit-measure/two_phases.conf
Successful configurations use SecRuleEngine On and ordinary pass,log rules.
loadFromUri result and parser error are printed, then two independent transactions
reuse that RulesSet. Public processURI arguments are URI, method, version:
processURI("/apple","GET","1.1"). Headers and body are processed in order, no
callback, network, body bytes, or intervention calls. Public m_rulesMessages is
read fresh, after headers, after body. Linked library is /usr/local v3.0.17 with
rpath. Runtime reports ModSecurity v3.0.17 (Linux).

## Measured outcomes
8 accepted final configurations, 2 rejected explicit default controls; all
accepted cases: URI/headers/body return 1, fresh records 0 in both transactions.
Single-phase cases headers/body retain 1 record. Two-phase headers retain phase-1
record only; body retains phase-1 then phase-2 records (2 total); repeat transaction
has the same records/counts without accumulation. Body snapshots repeat the
already retained phase-1 record; this is not an extra match.

- explicit.conf: load 1; record severity 3; associated public rule hasSeverity()
  true, severity() 3, maturity 7, accuracy 8, rev r1, ver v1; msg apple, data pear,
  tag plum.
- absent.conf: load 1; record severity 0, hasSeverity false, rule maturity/accuracy
  0; msg apple, data pear.
- zero.conf: load 1; explicit severity 0: record severity 0, hasSeverity true,
  severity() 0, maturity/accuracy 0. Thus severity absence is distinct from
  explicit zero via public hasSeverity, while these maturity/accuracy integer
  fields alone cannot distinguish absence from explicit zero.
- one_phase_before.conf / one_phase_after.conf: load 1 each; default declaration
  before OR after the rule supplies msg banana, data peach, record severity 4;
  associated rule hasSeverity false, maturity/accuracy 0. Tags kiwi then plum.
  Different IDs are 184604 and 184605 respectively.
- two_phases.conf: load 2. Both rules precede defaults. Phase 1 / ID 184606:
  banana, peach, severity 4, kiwi/plum. Phase 2 / ID 184607: mango, melon,
  severity 2, fig/plum. Both rules haveSeverity false, maturity/accuracy 0.
- override.conf: load 1. Rule precedes phase-1 default; explicit apple/pear,
  severity 3, maturity 7, accuracy 8 win. Tags still kiwi then plum.
- only_other_phase.conf: load 1. Phase-1 rule, only phase-2 default: empty msg/data,
  record severity 0, hasSeverity false; tag plum. No cross-phase default bleed.
- default_maturity.conf and default_accuracy.conf: load -1, parser error says
  action not suitable for SecDefaultActions; no transactions were created.

Public observability: m_rule.m_ruleId, m_message, m_data, m_severity, m_tags,
m_rule.hasSeverity()/severity(), m_rule.m_maturity/m_accuracy/m_rev/m_ver and
getPhase() were read from retained public RuleMessage records. No private field
or internal trace. Default severity can change retained m_severity without making
the associated rule's hasSeverity true. No inferred Rust API origin type is
asserted as native ABI/API parity; richer immutable pre-transaction readback is
Rust-only API shape. This client does not enumerate finalized native rules before
transaction creation, so that part is not a native parity claim.

## Raw evidence / limitations
*.out are final unnormalized complete combined stdout/stderr, including native
ordinary fallback server logs. Their timestamps/unique IDs are intentionally
preserved; compare semantic records/phase/order, not generated unique IDs.
Client records print stable fields; native fallback logs can precede HEADERS/BODY
return lines. There is no callback or log suppression.
initial/ retains first exploratory physical configurations and raw results.
Those unquoted maturity/accuracy values followed by further actions yielded
lexical rejection in several cases; quoting numeric metadata in final fixtures
resolved it. initial/ is NOT an accepted-fixture parity claim.
interleaved/ retains earlier final-fixture outputs with return output interleaved
into fallback logs. Final client computes returns before printing their lines.
make-fixtures.py preserves initial generation; do not rerun it to replace the
corrected final physical fixtures. reproduce.sh uses the actual final *.conf.
No chain/duplicate/standalone-SecAction coverage, response phases, malformed
numeric semantics, benchmark, or exhaustive syntax claim. No Rust measurement
or new incompatibility/gap is asserted here. Author must compare the exact same
physical final configs through real Rust public APIs and scope any gaps under
§5.5. Measurement design participation is not independent verification.
No new project Rust FFI/unsafe object was added or changed; §6.4 implementation
scope must be separately assessed by the author/reviewer.
