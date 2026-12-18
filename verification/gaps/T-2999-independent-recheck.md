# T-2999 independent recheck — 2026-12-18

## Scope and result

Checked out fixed current-main revision `00b7c8e8157936cb7abd0bc8e87f732201116268` on branch `kon-swarm/75036c3e782b4ba58cb1becd09261d21/T-2999`; working tree was clean before this report. This pass does **not** independently close any target record: author evidence and permanent regression declarations are not a substitute for rerunning each record's native fixture and Rust public-API regression at this exact revision.

The Rust library unit target was run successfully:

```text
cargo test -p modsec --lib --locked --offline
349 passed; 0 failed; 0 ignored
```

This broad unit run is useful baseline evidence, but does not establish that the specific integration regressions in the target records ran. No native fixture comparison was performed in this pass. Therefore all records below remain pending; no original evidence or SHA fields have been altered.

## Pending inventory

| Record | Current-main record present | Why still pending |
|---|---:|---|
| T-2980-KNOWN-EMPTY-HEADER-MACRO-001 | yes | Native reject/accept controls and named regression not rerun here. |
| ACT-METADATA-QUOTED-PAIR-001 | yes | Original/reduced native and public-API cases not rerun. |
| T-2982-BYTE-RANGE-INITIALIZATION | yes | Target-specific paired fixtures and regression not rerun. |
| T2525-002 | yes | SecAction metadata variants and target regression not rerun. |
| T-2635-UNQUOTED-SELECTOR-ALTERNATION-001 | yes | Selector alternation fixtures and target regression not rerun. |
| REG-ACTUAL-AUDIT-CTL-005 | yes | Audit-control paired observations and permanent regression not rerun. |
| AUDIT-STORAGE-EEXIST-001 | yes | EEXIST behavior and regression not rerun. |
| T2590-RULE-METADATA-EXPANSION | yes | Original/reduced metadata expansion cases not rerun. |
| UNIT-RESIDUAL-PUBLIC-API-001 | yes | Independent public API replay and relevant permanent tests not rerun. |
| T-2487-001/002 | yes | Both records' exact fixtures and variant regressions not rerun. |
| T2525-001 | yes | Numeric metadata boundary and controls not rerun. |
| T2483-001 | yes | Plural identity fixture and permanent regression not rerun. |
| T2906-ARGS-UNCHANGED-MM-001 | yes | Original and reduced ARGS/multiMatch fixtures not rerun. |
| T2524-SINGULAR-001 | yes | Large fixture matrix and focused Rust integration target not rerun. |
| T2531-001 | yes | SecAction source framing controls not rerun. |
| T-2474-001 | yes | Relevant implicit-transform/whole-TX fixture and regressions not rerun. |
| UNIT-SELECTION-IDENTITY-001 | yes | Partial evidence is explicitly insufficient; no independent authenticated replay performed. |

Record presence was checked at the assigned SHA using `ls verification/gaps` and targeted filename lookup. Verification status is deliberately unchanged. For full closure, rerun each original and reduced fixture, relevant variants against unmodified v3.0.17 and Rust public API, assert the permanent named regression passes, and bind the observations to this exact source SHA. `UNIT-SELECTION-IDENTITY-001` additionally needs resolution of its stated identity/selection evidence gaps; a generic unit run cannot supply it.

## Limits

No external traffic or sensitive payloads were used. This was a bounded verification pass, not a claim of compatibility or full record coverage. No files other than this report and the index link were changed.
