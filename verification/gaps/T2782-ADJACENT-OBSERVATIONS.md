# T2782 adjacent observations (OPEN)

Author discovery baseline 1971a30c0afbe6a652c2d2a6c4ca2629a20ddc66;
fixed-slice source c8446a501b5c181d75aa1d1bb124c4c976e91ef8.
All inputs, public clients, commands and raw results are under
verification/evidence/T2782-args-json/. Cases below index before/comparison.json
and after-final/comparison.json. No independent confirmation or closure is claimed.
No equal status code is substituted for metadata comparison.

Each heading is a separate stable scope, not a claim of common root cause.

## T2782-ARGS-TX-GROUP-001 — semantic difference, OPEN

base--query_interleaved: query apple=pear&berry=plum&apple=lime and empty JSON.
Native later witness is ARGS:berry|plum|3; Rust ARGS:apple|lime|3.
Form and caseless/early-nonmatch variants also discriminate. Retained singular
text now correctly selects berry/plum, but TX replay remains physical encounter
order in phase 2/3/5. Related known root class: T2680-QUERY-PATTERN-INTERLEAVED-TX-001
(pattern/append scope), ARGS-BARE-EVALUATION-001 (GET scope) and T-2770/#1326
(names scope). This fresh bare-combined-value scope is not closed by those fixes.
Physical candidate effects are deliberately unchanged in T2782.

## T2782-ARGS-SELECTED-COLLISION-001 — semantic difference, OPEN

selected--collision: URI /grove?json.apple=quince, object body with apple=pear
and berry=plum, selector ARGS:json.apple. Native hit TX:name/path ends in
ARGS:json.apple/quince; Rust ARGS:json.apple/pear. Both count two hits.
Retained direct singular data already agrees. This is different from T1518
retained ARGS:<name> macro source precedence: these values come from successful
operator candidates and TX actions, not argument interpolation in logdata.
T-2881 author investigation at baseline 960803a7f41c46230d80b8ed88a07e58c821bc21
confirms reverse successful-candidate TX ordering, per-hit capture provenance,
and literal source spelling differences. Bounded ordinary literal ARGS fix and
108 paired fixtures are in verification/evidence/T2881-selected/REPORT.md.
Baseline 72/108 exact callback/retained rows agree; fixed author source 108/108.
Independent validation, merge/fix SHA and closure remain pending; status OPEN.
Bare and multiMatch work is separate and is not redone by T-2881.

## T2782-ARGS-GET-BARE-PHASE2-NAME-001 — semantic difference, OPEN

get--query: one query fruit=quince plus JSON body. Native singular/TX name is
ARGS_GET:fruit; Rust fruit. This is not the literal phase-one physical-spelling
scope of ARGS-GET-LITERAL-PHYSICAL-NAME-001. Root cause investigation is HELD.

## T2782-ARGS-POST-BARE-NAME-001 — semantic difference, OPEN

post--form: apple=pear&berry=plum as application/x-www-form-urlencoded.
Native retained ARGS_POST:berry/plum, Rust ARGS_POST/pear; later native TX name
ARGS_POST:berry, Rust ARGS_POST (values/count agree for distinct names).
Key naming and singular selection are not repaired by the bare ARGS slice.

## T2782-ARGS-MULTIMATCH-DELIVERY-001 — semantic difference, OPEN

multimatch--single: one JSON leaf apple=pear with t:uppercase,multiMatch.
Native emits per-round callbacks/records (pear then PEAR with corresponding TX
count progress); Rust callbacks observe terminal replay state rather than each
round's own actions. Full ordered records are preserved, not reduced to a single
final line. Related broad multiMatch scheduling work is known, but equivalence of
root cause is not inferred. Chains, generalized transforms and further reduction
are HELD; no such production path is changed here.

## T2804 author follow-up (OPEN pending independent confirmation)

At baseline 44ccd12406e7d321eedbd58e27714ca4a108b81d both bare GET/POST
name residuals still reproduce. Production 6fec1df5b8ff8dc7f10c6294ad1a84b363508e79
corrects ordinary positive, non-chain/non-multiMatch, unmodified single-collection
physical labels and POST source-group singular/capture/TX projection. Original
`get--query`, `post--form`, anchored/interleaved variants and 500 expanded paired
fixtures are preserved in `verification/evidence/T2804-argument-context/` with
native-only permanent snapshots in the grouped request_count test target.
Author observations: all 500 expanded callback/retained row projections agree;
original 336-label replay improves 268 to 278 equal with no equal-case regression.
No Gap is closed by these author results. Negative selectors, chains, multiMatch,
unions/updates/exclusions and broad plural behavior are excluded from the new claim.
Selected JSON/query collisions, combined-ARGS TX ordering and multiMatch delivery
above remain OPEN and unchanged; #1345 appended targets are a separate scope.

## T2826 combined ARGS author follow-up (OPEN)

Discovery/current-main baseline: 805fc99e3aa21e535d4261e0041a30a066767040.
T2782-ARGS-TX-GROUP-001 reproduces on the merged T2804 revision, including the
query+form collision minimized in `T2826-combined-args/inputs/combined.body` and
`phase2.conf` with `/grove?Apple=pear&berry=plum&apple=lime`. Native final TX is
ARGS:citrus/orange/6; baseline Rust ARGS:apple/grape/6 while singular text already
selects citrus/orange. Complete input, both raw results, original fixture replay,
commands and limitations are in `../evidence/T2826-combined-args/REPORT.md`.

The author fix uses the complete combined source-name index projection for
ordinary positive, single, unmodified bare ARGS TX replay, singular context and
regex captures. Expanded paired fixtures improve 93/182 to 182/182; the original
336-case T2782 replay improves 278 to 313 equal with no previously equal case
regressing. These are deterministic author observations, not independent closure.
The 23 original unequal observations remain recorded and OPEN, including selected
JSON/query collision, negation and multiMatch. No JSON parser, appended-target or
removal semantics are claimed repaired. Independent confirmation/closure remains
required; this update does not close any Gap.
