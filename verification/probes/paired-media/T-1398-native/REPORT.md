# T-1398 native retained RESPONSE_BODY observation

Participating designer measurement, not independent verification or a Rust test. No repository changes. Repository snapshot used solely for fixture provenance: `68b511bbc93617df0c194b3e4f0a047d2356f4b9`. This is a moving-main snapshot, not the assignment/PR implementation head. Original T-1319 and #739 evidence was read and preserved, not replaced.

## Reproduction / exact inputs

Extract this archive in a scratch directory, then run `./reproduce.sh` and `cat check.stdout`. Requires installed unchanged `/usr/local` ModSecurity v3.0.17 and `g++`, `pkg-config`, Python 3. Exact compile command: `g++ -std=c++17 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity)`. The executable and source are included. No library source changes, instrumentation, network traffic, external targets, or Rust edits/tests were performed.

Original measured command on this host:

```
./native /workspace/verification/probes/paired-media/Reject.conf /workspace/verification/probes/paired-media/T-1342-inputs.tsv each
./native /workspace/verification/probes/paired-media/ProcessPartial.conf /workspace/verification/probes/paired-media/T-1342-inputs.tsv each
```

The original configs and fixture are retained byte-identically in `original/`. The root `exact-repository-*.stdout/.stderr` record those actual repository-path runs. Reproduction uses the copied original files so it does not require a checkout; absolute paths and timestamps in warning text will differ. SHA256: original Reject `9cf2c0be2d0b3e8c98149bc2fcf906392d7a67a922f43a6f7583ad56efd142f7`; ProcessPartial `fbcd8cc8296048fba7aa01b89dd22ebb2d66f03ba76d885e3fb9ccc70392516b`; six-row TSV `e783e4c7c2a2ad04c41a5fce24764721e135b8d39adf84fef0db7acb01f426ab`.

Enhanced root configs are different explicitly labelled inputs, not replacements for the original evidence. Both retain On/AccessOn, MIME text/plain, cap 5 and distinct Reject/ProcessPartial. Each adds delimited message and logdata expansion at phases 3/4/5 and direct pear, count-zero, count-one and empty-regex selector controls. Exact bytes are in `Reject.conf`, `ProcessPartial.conf`, `minimal.conf`, `inputs.tsv`; `make-fixtures.py` regenerates these. Root Reject SHA256 `d1c683e9e6dba7aaa42621bd6fa251f41c4b6b43383e947df8061f453f255d74`, ProcessPartial `6bf586400bece62912ee2c10ef14ea516eba1c1d067474fe6ba92ed489f758fa`, inputs `50aeb1ec07475ad49a7f60bbfd437e4b8644ed99b95800778e98f53e34f28c2a`.

Run `./native "$PWD/Reject.conf" "$PWD/inputs.tsv" each`, substituting ProcessPartial/minimal and each/defer-p4/defer-p5. Minimal config has only the phase5 delimited macro action and no other rules. Each fixture loads once and creates fresh transactions in row order, with GET `/fruit` HTTP/1.1, status 200, literal Content-Type and Content-Length, one complete body append. `processURI` arguments are URI, method, version in that order. Rows cover empty, pear(4), peach(5), banana(6), fresh pear for both MIME values, then a selected pear after unselected rows; final selected/unselected no-append rows are explicit additional controls. No-append records `append-skipped`, not a fabricated append return.

## Measured results

Original six-row fixture: retained rule 981501 always has `m_message="FRUIT_P5"`. Its `m_data` is pear/peach/empty for selected Reject, pear/peach/banan for selected ProcessPartial, and empty for all unselected rows. Original message is constant, so it cannot establish message macro expansion. Enhanced/minimal fixtures establish that separately below.

| Input | P4 executed? | P5 retained m_message / m_data | retained host-API buffer |
|---|---|---|---|
| selected empty | yes | P5<> / D5<> | empty |
| selected pear | yes | P5<pear> / D5<pear> | pear |
| selected peach | yes | P5<peach> / D5<peach> | peach |
| selected banana Reject | yes when explicitly continued | P5<> / D5<> | empty |
| selected banana ProcessPartial | yes | P5<banan> / D5<banan> | banan |
| unselected, every size | no | P5<> / D5<> | empty |
| selected/unselected no append | yes/no respectively | P5<> / D5<> | empty |

At phase3, before append, P3<> / D3<> are retained for every row. At phase4 selected rows have P4<body> / D4<body> using the same retained bytes as phase5; unselected rows have **no phase4 messages**, not a phase4 empty-body action match. At phase5 all rows have the delimited message/data above. Earlier phase messages remain retained without later macro re-expansion. Host input string is unchanged in every case, including full banana when retained body is empty or banan. Fresh selected pear after both selected/unselected rows returns pear, not prior empty/partial state.

**Empty versus absent:** direct `&RESPONSE_BODY @eq 1` matches at phase3 and phase5 for every enhanced row, including no-append. Count-zero never matches. `RESPONSE_BODY @rx ^$` matches when the corresponding view is empty; the pear direct selector matches only actual retained pear. Thus these native observations establish a present empty variable, not merely missing text in a logger and not an absent selector. The Rust unavailable/error distinction must be measured by the author; this artifact contains no Rust conclusion.

Every phase4/phase5 call returns integer 1. Immediate intervention polling observes 403/disruptive only for selected banana Reject; repeat polling is inactive. Other immediate polls are inactive with untouched caller status default 200. **Append return correction:** selected banana ProcessPartial returns integer **0**; other appends return 1. Historical T-1319 prose's “1 for every input” does not agree with this rerun (both copied original and exact repository fixtures). Preserve prior evidence, do not silently rewrite it, and do not conflate append return with macro/retained-body behavior. No submission-status change is requested by this finding.

Delayed polls are controls, not substitutes for immediate observation. In enhanced Reject fixture, rule processing consumes a pending intervention before delayed P4/P5 polls. Minimal phase5-only fixture preserves the selected over-cap intervention through phase4 when deferred to P4; its phase5 rule consumes it before deferred P5. Rule-marker execution and phase rc are therefore not evidence of absence of an earlier intervention.

## Evidence, environment and checks

`environment.txt/.stderr`: UTC, compiler, runtime version, ldd, configured optional components, archive/library hashes, license/security-policy text. `source-integrity.txt` compares release archive bytes against four relevant local source/header files; all match. Archive SHA256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Installed shared library is dynamically resolved under /usr/local. No modified native build or instrumentation was used. `local-advisory-identifiers.txt` records published advisory IDs already present in the release CHANGES and the local SECURITY policy was read. Apache-2.0 license was checked locally; no dependencies were added. No current online advisory-completeness claim is made and no live queries were needed.

Build: both clients passed C++17 warnings-as-errors compilation; separate build stdout/stderr retained. Measurement: 117 root enhanced/minimal transactions (3 configs x 3 poll modes x 13 rows), 12 exact-repository transactions, plus 12 copied-original transactions. `python3 check-observations.py` passed **2957 assertions**, checking raw public message fields, retained body, direct selectors, earlier-message stability, phase skipping, append returns, immediate intervention and host stability. Check count includes raw marker-line parse assertions, not 2957 distinct cases. Source, fixture, commands and complete raw stdout/stderr are included. `SHA256SUMS` covers files other than itself. `setup-failure/` preserves the rejected initial empty-argument `@streq` configuration; it was a fixture syntax error, not an engine discrepancy, and was replaced by accepted `@rx ^$` before measurement.

Limitations: native participating measurement only; author must pair integrated Rust new submission and legacy attachment with the same physical configs/rows and retain their exact SHA. No independent verification, broad macro semantics, streaming, request errors, access-off, arbitrary MIME normalization, headers policy, persistence, traffic, corpus, vulnerability or security testing. No Rust build/test/Clippy/fmt was performed or implied. Narrow public-API snapshots can allocate body copies, as the existing public client does; no native internals were instrumented. Count semantics are reported to disambiguate observed native empty/absent behavior, not a demand to expand the macro-only implementation scope.
