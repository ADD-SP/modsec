# AUDIT-JSON-MISSING-FACTS-001

- Category: semantic difference
- Status: open (bounded fix; independent integrated closure outstanding)
- Scope: configured JSON Serial/Concurrent audit, absent connection or response headers
- Discovery revision: 2c9d05ee4215b1c9bcaa5d5fa764843924c5e774
- Reproduction revision: e004aee19701ef9de863d23c588474fc4e8ffa43
- Task: T-2916; discovery T-2904
- Paired BEFORE/AFTER artifact: 98ba5f30-dff5-46d1-b776-43675961985d
- Paired artifact SHA256: 544ec3cb02116620baa77b626f77d9db275898b283e966e265aca9a3e3c61e3e
- Tested integrated repair revision: 01f959279d1ed19ab00cfb48018efb1cc5318ac2
- Independent closure: outstanding
- Parent: GAP-0110-audit-log-parts.md
- Related, distinct root cause: REG-ACTUAL-AUDIT-LOGGING-004 (unavailable denied Native records)
- Discovery artifact: 3408d94b-413d-44bc-bbe5-b8785f60fa96
- Artifact SHA256: 9a94c138011507fe53ab92355100a470d21363b486fb4d5106ce5a73e8b86731

## Counterexample and actual behavior

T-2904 retained 12 groups/72 transactions per engine. On selected transactions,
native logs four JSON records per group despite missing processConnection or no
response-header additions. Rust logs none and returns typed
Serialization(IncompleteConnectionFacts) or Serialization(MissingSectionFacts(F)).
Unselected logging completes; complete-fact controls match. This is not a control
selection difference and not the distinct unavailable-denied-record root cause.

Fresh participating-author reproduction in `verification/audit-missing-facts/`
uses fresh willow rules/inputs, 54 groups/324 transactions per engine, both writers,
implicit/ABCFHZ/ABIJDEFHZ, initially Off/On/RelevantOnly. BEFORE 18 complete groups
match; all 36 missing-fact groups differ. Native has empty IP strings/zero ports
when connection processing is omitted, and empty F headers when none were added.
The source, commands, exact rules/schedules, selection and normalization contract
are documented there; paired evidence is retained separately by immutable artifact.

## Root cause and bounded repair

Configured writers reused a strict explicit host-context serializer. That API
requires connection/F facts instead of native's constructor-initial values. An
internal configured-only JSON projection now uses empty addresses/zero ports for
each absent connection member, and empty selected F headers for an absent slice.
Present data is not replaced. Explicit serializer contracts, malformed present
fact errors, other missing mandatory facts, and failed-write sticky errors remain.
Native framing, eligibility and transaction state are unchanged. No new dependencies,
FFI, unsafe or filesystem authorization changes. Partial individual connection
members are covered as Rust API boundaries, not claimed native API counterparts.

AFTER participating-author comparison: all 54 complete normalized ordered JSON
record groups match, including selection and duplicate member order. This is
bounded evidence, not full audit parity or independent closure.

Permanent regressions: shared `audit_harness::missing_facts` tests exercise
Serial/Concurrent, four part selections including AZ with unselected F, all three
initial audit modes, complete/absent/partial connection members, absent F, combined
missing connection+F, exactly-once logging, strict public API errors and malformed
present facts with sticky typed failure and zero output. Existing Native and JSON
strict API regressions are retained. Gap stays open for independent integrated
confirmation; §2.2 transition has not been met.
