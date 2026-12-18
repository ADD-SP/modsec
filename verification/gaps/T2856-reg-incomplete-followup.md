# T2856 REG incomplete execution follow-up

- Category: verification fault / semantic difference / pending investigation
- Status: open; partial tool correction, independent revalidation pending
- Discovered production SHA: f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284 (T2843)
- Reobserved fixed production SHA: 76eb179f4bd72b3ab0df65c68835918d9baace9c
- Measured verifier: cfe384acf63987f805bd5974eee6d8e0226430db
- Task: T-2856; predecessor: T2843-REG-INVENTORY-OBSERVATION
- Evidence: ../modsecurity-regression/evidence/T2856/REPORT.md,
  incomplete-cases.jsonl (all 36 historical IDs), checks.json; raw archive ID and
  line mapping in report. Inputs, expectations and actual results are permanent.

| Stable root ID | Category/status | Cases | Expected/reference vs actual | Repair boundary |
| --- | --- | --- | --- | --- |
| T2856-REG-UTC-JAIL | verification fault; corrected, awaiting independent revalidation | 8 TIME-family originals | native completes; Rust errored on missing named UTC TZif; corrected environment completes all phases, original Rust debug assertions still fail | full_inventory.py copies identical named-zone bytes; no production change |
| T2856-REG-RESOURCE-KEY-MACRO | semantic difference; open | action-setrsc#1; collection-resource#1/#2 | native completes; Rust State::InvalidMacro for REQUEST_COOKIES / ARGS.resource | expand_resource_key permits only TX./REQUEST_HEADERS; production repair separate |
| T2856-REG-SESSION-SETVAR | semantic difference; open | action-skip#1/#3 | native completes; Rust State::InvalidName SESSION.score | SESSION dispatch/name validation; production repair separate |
| T2856-REG-EXPANDED-TX-NAME | semantic difference; open | collection-tx-with-macro#2 | native completes; Rust State::InvalidName expanded punctuation/trailing percent | ordinary expanded TX destination validator; production repair separate |
| T2856-REG-BARE-GLOBAL | semantic difference; open | issue-1831#3 | native completes; Rust State::InvalidSetVar for implicit assignment | GLOBAL equals-separator requirement; production repair separate |
| T2856-REG-IP-RULE-MSG | semantic difference; open | variable-RULE#7 | native completes; Rust State::InvalidMacro RULE.msg | IP RHS context; production repair separate |
| T2856-REG-UNREEXECUTED | pending investigation; open | remaining 20 historical incomplete IDs in index | no current result; preserved original assertion/input, no inferred typed cause | bounded policy scope, no excluded/adversarial execution |
| T2856-REG-HOST-FIDELITY | verification fault/missing contract; open | original metadata/collection/server-error/audit scope | bounded retained metadata now compared; full collections/rendering/audit equivalence still unavailable | no native private-header instrumentation or invented log text |

Four remote-resource originals remain held under the predecessor record. Neither
an observed typed error nor a passed partial projection closes a compatibility
Gap. The §2.2 transition remains unmet. Reexecution and future production repairs
must append independent results at their exact fixed SHAs before any closure.

## Historical read-only supplement

After Driver granted archive access, every old error's actual attempted/completed/
skipped prefix and diagnostic was added to the per-case index. No archive program
or excluded original was executed. Among the 20 not reexecuted: four expanded TX
name rejections, one TX selector-name rejection, four PCRE match-limit errors,
four dynamic PCRE compile errors, five multipart macro errors, two XML lifecycle
prior-failure markers. These are display-only historical diagnosis families, not
new typed results or independently confirmed current engine roots. The first
causal XML failure remains pending investigation; the marker is not a substitute
for that observation. See REPORT.md for exact IDs and evidence boundaries.

## T2897 implementation update (not closure)

`T2856-REG-EXPANDED-TX-NAME` remains open. The candidate at
`4471a7d87443a83f97c672da219338565b3e439e` separates expanded name data from
assignment syntax and consumes native macro-close percent syntax. The exact
original now completes all phases; its original Rust debug predicate still
fails and is not counted as passed. Independent confirmation is pending.
See [structured entry](T2856-reg-expanded-tx-name.json) and
[paired author evidence](../tx-expanded-destination/README.md).
