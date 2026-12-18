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
Root cause beyond this ordering observation is HELD.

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
