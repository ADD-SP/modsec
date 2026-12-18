# ARGS-GET-BARE-CAPTURE-001

- Category: semantic difference; status: open, not fixed by T-2608.
- Observed baseline: `ef0004b1564320407327178b85692397eb3a2b65` (unchanged production in fixture checkpoint `c6d47249be3b2dab9bf28c56ccf39111f958760a`).
- Scope: ordinary standalone positive phase-1 bare ARGS_GET with regex capture and multiple distinct matching physical values. Captures are explicitly preserved by the name-only patch.
- Input: `verification/query-singular-name/rules.conf`, URI `/garden?Dill=pear&Basil=lime&Dill=plum`. Native v3.0.17 final TX.1 is `lime`; Rust before and after is `pear`. Same-rule and subsequent TX readback expose it. Reverse-group control `/garden?Basil=lime&Dill=plum&Dill=pear`: native `pear`, Rust `lime`.
- Root-cause boundary: current Rust retained capture is first matching capture; native final capture follows final applicable traversal for these inputs. No capture/replay repair attempted or implied.
- Evidence: `native.out`, `before.out`, `after.out`, full rules and ordered input list in `verification/query-singular-name/`. `compare.py` asserts exactly four unchanged capture-field residual message records in these two transactions, while requiring all remaining fields to agree after the name fix. Single-value, duplicate-equal and no-hit controls included.
- Reproduction: see the bilingual evidence README. Participating-author observations only, independent confirmation pending. No broad compatibility conclusion.

- T-2613 integration follow-up: #1258 reconciles merged #1256 and updates only
  the two superseded current-capture expectations in `query_singular_name.rs`.
  Historical T-2608 raw outputs and comparator remain unchanged as discovery
  evidence. Candidate repair, scope and independent confirmation tracking continue
  in `T2613-bare-query-capture.md`; this record is not independently closed.
