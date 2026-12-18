# T2813: multiMatch spelling and header-value rounds

Participating-author evidence only; Gaps remain open for independent verification.
Baseline: `44ccd12406e7d321eedbd58e27714ca4a108b81d`.
Production implementation: `37dac568b84d6b44856558288e883b44bcf9e783`.

## Design and scope

The original T2791 `collection-tx.json#6` does not expose an unsupported target
combination: it uses lowercase `multimatch`, while compiler action dispatch only
recognized exact `multiMatch`. The native generated scanner uses `(?i:multiMatch)`.
Use ASCII-insensitive action comparison without altering arguments, custom action
names, or other action families. Existing unsupported-condition checks remain.

A minimized ordinary header example also exposed an existing runtime difference:
`Pear`, `lowercase`, `removeWhitespace` produced three action executions, while
pristine native produces two. Extend existing method adjacent-round suppression
to REQUEST_HEADERS values only. Compare adjacent results within each physical
candidate, not globally: equal physical headers both execute, and returning to
an earlier value after an intervening change is a new round. No change to custom
transformation invocation, RHS expansion, assignment machinery or operator code.

Excluded: ruleEngine modes, ctl target removal, macro implementation, name
collections (including peer T2794-NAME-MULTIMATCH-001), other target-family round
semantics, broad chain equivalence, script/external/persistent effects, full
logging and debug/audit compatibility. SecAction status/block are already
implemented on this checkout. Concrete overlap checks with body, appended query,
audit and CRS host peers found no conflicting production changes.

## Evidence and reproduction

`evidence/collection-tx.json` is a byte-identical upstream original file;
`original.conf` is the exact LF-joined original #6 rules. The archive contains
before/after raw frames, results, manifests, source copies, original expectations,
commands, original hashes, version/configuration metadata and logs. No official
source, input or expectation modifications or instrumentation. Inputs are inert
local synthetic transactions, never sent over a network.

```
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
 /opt/modsecurity-3.0.17/test/test-cases/regression \
 --execute-file collection-tx.json \
 --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-original
python3 verification/modsecurity-regression/paired.py \
 verification/ordinary-multimatch/evidence --execute-file controls.json \
 --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-controls
g++ -std=c++17 -Wall -Wextra -Werror \
 verification/ordinary-multimatch/evidence/native.cpp \
 $(pkg-config --cflags --libs modsecurity) -o /tmp/header-rounds
/tmp/header-rounds verification/ordinary-multimatch/evidence/minimized.conf Pear
```

Native public `whoAmI()` and pkg-config both report v3.0.17; the Appendix A
source archive hash is verified in versions.txt and manifests. Existing paired
native client uses public callbacks/logs only, with upstream debug level 9.
The standalone minimized client uses public intervention status as a TX witness:
410 + number of rounds. Values Pear / PEAR / `P e a r` / Plum give 412 / 411 /
411 / 410. Raw per-case paired data is authoritative; non-deterministic timestamps
and transaction IDs are not compared. No normalization merges transactions.

### Actual results and limits

- Before: original #6 native accepts, Rust rejects unsupported `multimatch`.
- After: all six original collection-tx rulesets load and complete both phase
  sequences; native assertions 6 passed, Rust 1 passed / 5 HELD for incomplete
  debug projections. Host status/interventions equal on all six; ordinary
  messages equal on five. Original #6 TX score is 40 in the permanent regression.
- 24 synthetic paired transactions cover four spellings, unchanged/changed/miss/
  empty inputs and two independent header values. Both sides load and finish,
  witnesses agree (2/1/1/0/0/4 rounds for each spelling), original status predicates
  pass. Four invalid-argument controls are conservatively HELD by the paired
  adapter, not counted as executed. Rust regression checks typed Syntax errors;
  the standalone native client can reproduce native rejection directly.
- **Remaining observed difference:** native retains one ordinary header-rule
  message per matching round, whereas Rust retains one per rule. Original #6 has
  six native rule-4 records versus one Rust record. Eight synthetic pairs also
  differ in that channel; all raw differences remain in the open Gap records.
  This PR claims admission and TX effect coverage, not full message equivalence.
- The original adapter holds complete debug/error/audit channels, captures not
  exposed through witnesses, severity/version/revision and connection/URI return
  equivalence. No random/full REG/CRS compatibility claim or self-closure.

## Quality and affected inventory

Normal/boundary/error regressions are grouped in the existing
`default_action_groups` target. Four new tests cover original #6, all action
spellings, unchanged/returning rounds, misses, empty/no headers, literal/pattern/
whole-header selectors, equal-valued physical duplicates, fresh transaction
isolation, invalid arguments and preserved unsupported-condition rejection.
The initial regression intentionally failed (archive includes the raw result).
Existing ignored tests are not newly skipped or counted as passes.

§6.2: Cargo.toml/Cargo.lock unchanged; no added/upgraded direct, transitive,
build or dev dependency, version/source/license/advisory admission delta.
Existing pcre2, libinjection, XML and system-clock dependency contracts unchanged.

§6.4: direct new/modified project-authored unsafe functions, unsafe blocks,
safe functions containing unsafe, and unsafe impls: **none**. Indirectly affected
project-authored unsafe-bearing entry points are
`modsec::detector::detect_sqli(&[u8])` and
`modsec::detector::detect_xss(&[u8])`: newly admitted action spellings and fewer
unchanged header operator rounds can reach their existing C calls via
`evaluate::request_headers` MethodOperator dispatch. Their contracts, slices,
lifetimes, FFI ABI, ownership and concurrency invariants are unchanged; dedicated
independent Safety evidence is still required for this indirect inventory.
No unsafe impl is introduced or affected. Regex uses the unchanged dependency's
safe Rust wrapper. Transformations and compiler comparison use safe Rust.
Other project unsafe clock/audit/source-loading paths are not changed in inputs,
call ordering, invariants or storage by this patch. Independent reviewers must
reassess this bounded inventory rather than infer safety from ordinary tests.

Final build/test/fmt/Clippy results will be recorded on the PR for the exact head.
