# T2255-NAMES-PATTERN-001 — regex ARGS_GET_NAMES selection

Status: **production fix and regression implemented; independent exact-head confirmation pending**.
Discovery source: public PR #1082 comment #7800732748; wording erratum #7800747051.
The exact public comment and extracted fenced fixtures are retained in
[`evidence/T2255-NAMES-PATTERN-001/`](evidence/T2255-NAMES-PATTERN-001/).

At the original public input `/market?HaMpEr=APRICOT`, before this fix the
installed v3.0.17 selected the case-insensitive slash name pattern, reported
count 1, selected physical name `HaMpEr`, and propagated that value/name to
later effects. Rust reported zero and no selected-name effect. See the paired
raw/normalized records, hashes and reproduction instructions in the evidence
directory. The before measurement is author-side Designer evidence, not an
independent conclusion.

The participating Designer later measured Rust-only AFTER at
`1ceccb28e0c262512c783621a3edf2a191a4add1` against restored, hash-verified
copies of the original shared files and reused the original native records.
The complete source/raw/normalized bundle is retained under
[`evidence/T2255-NAMES-PATTERN-001/paired-1ceccb28/`](evidence/T2255-NAMES-PATTERN-001/paired-1ceccb28/).
Historical inode continuity was lost during workspace reset and is explicitly
not claimed. At that endpoint, counts were equal 177/177 and the public
singleton tx0 matched, but distinct-name fruit log context still differed:
native reported the last matched physical name while Rust reported an earlier
candidate. Later TX effects agreed. The current production change updates the
singular context to the final matching candidate; its shared-binary regression
asserts final physical-name value, count, per-candidate TX effects and later
state. Designer AFTER rerun was requested for the exact production checkpoint
`ca2aadfda950608f7220fee9dd4c6fdcb2311811`; until received, this is not a
claim that the paired counterexample is independently closed. Bare
`ARGS_GET_NAMES` is explicitly excluded from slash-pattern effect replay.

The production correction extends compiled selector activation to
`ARGS_GET_NAMES`, resolves slash selectors from the same physical selected
candidates used by count matching, and preserves original selected-name bytes
as the value and matched name. The shared-binary regression checks a case
variant, a nonmatching field, a numeric count, inline case reset, actual
selected name/value and later TX effects. Existing `request_count` coverage
also exercises ordinary ARGS_GET selection and counts.

The separate literal duplicate action-multiplicity discrepancy
`T2255-NAMES-DUPLICATE-002` remains open and is not changed here. Broader
ARGS_GET metadata and combined bare ARGS_NAMES are outside scope. The count
selector's diagnostic `MATCHED_VAR_NAME` (regex metadata) is distinct from
the physical selected-name value/name used by the later value rule.

No FFI or unsafe source was added or modified. No project-authored §6.4 object
is identified as directly or indirectly affected by this safe-Rust selector
change. Independent AFTER comparison and full-head review are pending; do not
close this record until those and the required permanent regression are
confirmed.
