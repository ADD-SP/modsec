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

## T2884 bounded cumulative-main reexecution (author evidence)

Base `960803a7f41c46230d80b8ed88a07e58c821bc21` includes #1383/#1384.
The same 16 admitted originals were actually paired with identical UTC TZif bytes.
Five still returned State errors: three RESOURCE keys, expanded TX destination,
IP RULE.msg. SESSION (#1/#3) and bare GLOBAL now complete; this does not prove
all collection values or original debug predicates compatible.

T2884 repairs only `T2856-REG-RESOURCE-KEY-MACRO`, adding named request-argument
and cookie key expansion and single-pass value handling. On the measured repair,
14 originals complete all phases and two retain the above TX/IP errors. The 14
complete originals fail original Rust debug predicates, not phase execution.
Native original assertions pass 16/16. Full collection, audit and rendering
observations remain limited by the existing adapter. All roots stay open pending
independent revalidation; no other held original was executed. Exact ID-indexed
checks and observations: `../modsecurity-regression/evidence/T2884/originals.jsonl`.

## T2897 implementation update (not closure)

`T2856-REG-EXPANDED-TX-NAME` remains open. The candidate at
`4471a7d87443a83f97c672da219338565b3e439e` separates expanded name data from
assignment syntax and consumes native macro-close percent syntax. The exact
original now completes all phases; its original Rust debug predicate still
fails and is not counted as passed. Independent confirmation is pending.
See [structured entry](T2856-reg-expanded-tx-name.json) and
[paired author evidence](../tx-expanded-destination/README.md).

## T2897 integration of public main (not new paired evidence)

Merged public main `2c9d05ee4215b1c9bcaa5d5fa764843924c5e774` from
T2905 into the candidate branch. Both historical sections above are retained:
T2884 measures its RESOURCE repair and T2897 measures the later TX repair;
the observations refer to different revisions and must not be conflated.
The merge itself does not close any Gap or turn a debug-predicate omission
into a typed State failure. See PR #1405 comment 7838342512 for the conflict.

## T2897 integration including RULE.msg IP repair (not closure)

The subsequent integration includes public main
`e004aee19701ef9de863d23c588474fc4e8ffa43` from granted T2913,
including #1402. The T2884 and T2897 observations above remain historical,
revision-specific evidence; the new RULE.msg/IP evidence is separately retained
in `REG-RULE-MSG-IP-001.json` and `../rule-msg-ip/`. No original debug
predicate failure is reclassified or erased. The composition regression
`collection_state::rule_msg_ip::expanded_tx_destination_composes_with_ip_rule_message_assignment`
checks expanded TX punctuation readback into RULE.msg/IP with persistent readback.
Integration tests are not new native paired evidence and do not close any Gap.

## PR #1584 native-control parity correction (author change, open)

At PR head `933143bc8849660c7e38696e4e0125078af0da28`, the expanded-TX
destination validator stopped rejecting control characters, while retaining
empty-name handling and the typed `InvalidName` for malformed UTF-8. This
corrects the earlier assertion that newline/control rejection was intentional.
Driver-reported paired v3.0.17 probe evidence (`168183b0` integration,
message event 1803778) says UTF-8, DEL, TAB, SOH, US, and LF agreed 9/9; the
prior #1584 head disagreed by rejecting controls. The permanent
`ordinary_macro_setvars` regression now accepts the control-byte variants and
keeps the invalid-UTF-8 typed-error control. Exact current native behavior for
invalid UTF-8 remains unestablished and must not be inferred from that probe.
The semantic-difference record remains open pending independent native
revalidation; see PR #1584 and its validation/evidence limits.
