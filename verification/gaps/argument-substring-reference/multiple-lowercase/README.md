---
id: ARGUMENT-SUBSTRING-REFERENCE-001
category: missing-functionality
status: partially-implemented
task: T-2604
found_at: 4e14aaa924e676723ae29ed6d31478300bbbed3e
independent_reverification: pending
---

# Multiple physical matches and lowercase provenance

Public #1190 comment 7816143348 reports two remaining ordinary metadata gaps:
multiple guava hits and one `t:lowercase` GUAVA hit. Prior confirmed singleton
and nonmatching-neighbor evidence is preserved, not replaced. This increment
uses fresh in-memory public-API clients and garden labels, no private captures,
external traffic, official/security suites, instrumentation or patched native code.

## Inputs and raw observations

`cases.tsv` columns are label, target, transformations after `t:`, URI, native
reference (`-` means no delivery), native selected logdata and retained Rust
selected logdata. Full rules are printed in the native outputs: engine On,
phase-1 `@contains guava`, `id:260401,pass,log`, explicit `t:none` (optionally
followed by `t:lowercase`), `msg:'garden label'`. The selection observation adds
`logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'` without changing evaluation.
Both clients create two fresh transactions per rule and use GET, HTTP/1.1 and a
standard `Host: garden.example` header. `native.out` is the initial reference
measurement; `native-selection.out` adds the previously unmeasured selected-context
channel. No earlier reference confirmation is discarded. Raw native IDs remain
in their individual records; comparisons associate case and transaction ordinal,
not nondeterministic ID values or full error-log prose.

`before.out` is the failing Rust regression on the assigned engine fork, with
its original five-column fixtures and public client retained at commit
1066eaae159040b6f27ce5a83b1df0ec909ca964. It confirms eight differing cases
per transaction: multiple, lowercase, neighbors, adjacent, lower_same, bare_lower,
bare_multiple and lower_multiple. Singleton t:none and nonmatching controls pass.
`after.out` records the strengthened final public-API regression; it compares
complete retained/host reasons, reference order, original byte spans, actual
transformed subjects, first substring offsets, transform paths, variable identity,
rule/message, phase and transaction association, callback counts, repeat-phase
idempotence and fresh-transaction isolation. All 13 cases / 26 transactions finish
Continue (native stage returns 1,1, no intervention).

Reduced distinguishing examples (GET):

| URI / mode | Native reference, now propagated by Rust |
| --- | --- |
| `/orchard?label=guava&label=guava`, ARGS:label | `o0,5v31,5o0,5v19,5` |
| `/orchard?label=GUAVA`, ARGS_GET:label, lowercase | `o0,5v19,5t:lowercase` |
| `/garden?label=plum&label=ripeguava&label=guavaguava&label=plum`, ARGS_GET:label | `o0,5v45,10o4,5v29,9` |
| `/garden?label=plum&label=guava&label=guava&label=plum`, ARGS_GET:label | `o0,5v41,5o0,5v29,5` |

The lower_same control retains `t:lowercase` even when bytes do not change.
Uppercase without the transform, transformed PLUM and absent key do not deliver.
Bare ARGS and lowercase-plus-multiple composition are separately covered, not
inferred from keyed plain hits. Equal pear neighbors retain their own existing
fixture in `ordinary_equal_pear_neighbors_keep_distinct_origins`.

## Root cause and design

The old eligibility gate excluded all transformations; the reason gate required
exactly one hit. Physical hit snapshots were already captured by real Contains
evaluation and identity-based parser-origin lookup. Extend the eligibility gate
to exactly one built-in lowercase transform, snapshot its executed provenance
(even if unchanged), and retain all successful physical snapshots. Rank metadata
from the complete candidate list before filtering: keyed lookup uses reverse
physical occurrence order; bare ARGS uses the existing safe collection-order
model. Sorting only the copied explanation avoids changing evaluation, actions,
singular selection or host argument order. Never find an origin by equal bytes.
A count mismatch or unavailable order/origin suppresses the explanation rather
than manufacturing partial facts. Existing unsupported paths remain unsupported.

## Historical selection difference (superseded expectation after #1254)

At the original #1253 measurement, `ARGUMENT-BARE-SUBSTRING-SELECTION-001`,
category semantic-difference, found at
4e14aaa924e676723ae29ed6d31478300bbbed3e, was **open**: the bare_multiple
fixture yields native `ARGS:label=ripeguava` versus Rust `ARGS:bed=guava` in
singular MATCHED_VAR logdata. This is not an offset difference and is not fixed
by reordering reasons. The permanent fixture separately asserts both measured
selections, retaining current Rust behavior as explicitly required. The metadata
reference sequence agrees (`o0,5v16,5o0,5v28,10o4,5v45,9`). No full compatibility
claim is made for this companion observation; broader bare-selection work needs
separate authorization. Keyed selections and the other bare singleton agree.

T-2626 follow-up: #1254's source-group singular-context projection now agrees with
that native selection. The former seventh-column Rust expectation was stale,
not a product regression. Only that expectation is corrected; all original
metadata assertions remain, and native/Rust selection equality now applies to
every matched case. A reversed source-group variant is added. The original
13-case input and native receipts remain traceable in
`../selection-baseline/`; the current fixture has 14 cases / 28 transactions.
See `../selection-baseline/README.md` for paired evidence and the verification
fault record. Original source-group semantic gaps remain pending independent
integrated verification; this author update does not close them.

## Reproduction and scope

From repository root, inherited Cargo settings and locked dependencies:

```sh
c++ -std=c++17 verification/gaps/argument-substring-reference/multiple-lowercase/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t2604-native
/tmp/t2604-native verification/gaps/argument-substring-reference/multiple-lowercase/cases.tsv
cargo test -p modsec --test message_logging --locked argument_substring::ordinary_garden_multiple_and_lowercase_references -- --exact --nocapture
cargo test -p modsec --test message_logging --locked argument_substring::ordinary_equal_pear_neighbors_keep_distinct_origins -- --exact
```

Versions/provenance: `versions.txt`. Separate final check receipts are on the PR.
The original native.out predates the selection logdata action; its exact client
is at 1066eaae159040b6f27ce5a83b1df0ec909ca964. No dependency changes, FFI or
unsafe object/contract changes (direct or indirect); the added code and the
collection-order model are safe Rust. Checks are ordinary selected cases only,
not workspace/security suites. Names, encoding, other transformations, chains,
multiMatch, dynamic/empty operands, body origins and later phases remain outside
this slice. The parent gap is not closed by author measurements or these fixes;
independent review/integrated verification is still required.
