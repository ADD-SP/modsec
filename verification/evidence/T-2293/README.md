# T-2293 author-participating severity evidence (BEFORE)

This is participating design evidence, NOT independent verification or a safety report.
Actual task fork: `34482c9ce239322e5d5be15df22922aa3a923cb2`, obtained from
`get_task(T-2293).workspace.base`. Mounted moving HEAD was not used as the baseline.
A disposable shared Git clone was checked out detached at that exact fork; tracked
source was clean before adding the provided observation client as an untracked example.
No product edits, implementation commits, native patches, instrumentation, network,
intervention calls, audit destinations/files, or clock observations were used.

## Findings (actual public readback)

226 fixed benign severity-table configurations, each loaded once per implementation.
Accepted configurations execute fresh GET, POST, GET transactions on `/fruit`.
Both clients read exactly the SAME physical `inputs/*.conf` files, without rewriting.

* All 8 uppercase labels, lowercase aliases, `wArNiNg`, and numeric 0..7 retain
  the expected 0..7 severity values across explicit SecRule/SecAction, inherited
  phase-1 defaults, explicit NOTICE overriding defaults, and inherited phase-2
  defaults on rules/actions. Messages preserve apple/pear and plum/empty association.
* Numeric **8 is accepted and retained as 8 by BOTH**, including defaults.
* Explicit **-1 is accepted by baseline Rust** (retained -1), but **rejected at load
  by installed v3.0.17**, on both SecRule and SecAction. Defaults -1 reject on both.
  Inputs `26_rule.conf` and `26_action.conf` are the concrete discrepancies.
* Invalid ordinary label BANANA rejects everywhere measured on both engines.
* Omitted native public severity is 0; Rust public severity is None. This is exposed
  separately, not asserted identical. The optional absent-as-zero comparison is
  explicitly additional normalization, not a claim of exact optional API equality.
* `%{RULE.severity}` expands to empty logdata on BOTH in these measured contexts,
  including rules with inherited nonzero default severity.
* Nonmatching POST suppresses SecRule messages; SecAction still emits. Fresh GET
  repeats first GET observations. No cross-transaction identity equivalence is claimed.
* Native public URI/headers/body returns are 1; Rust headers/body return Continue.

Known-answer assertions: 452 engine/configuration checks, 450 pass; the only 2
failures are Rust accepting explicit -1. Ordered messages, actual values, phase,
association, fresh-transaction behavior, and public returns are checked against
literal constants independently of cross-engine equality. Comparator self-controls
accept identical records and detect changed severity, phase, message, and load.
`before/assertions.json` separates these assertion results from actual records.

Exact normalized message equality differs for 56 inputs (54 optional absence
representations plus 2 load mismatches). Additional absent-as-zero comparison leaves
only the 2 explicit -1 discrepancies. Actual files preserve absence as `absent`.

## Public APIs and recording

Native uses unmodified installed libmodsecurity via pkg-config, RulesSet.load,
Transaction.processURI(uri,method,version), processRequestHeaders/processRequestBody,
and tx.m_rulesMessages. Native message phase is `RuleMessage.getPhase()` directly:
it already yields ordinary 1/2 (not +1). A no-op public server callback suppresses
unrequested host log rendering; host delivery is NOT measured.
Rust uses Engine.load, Request::with_uri, transaction phase methods,
`tx.messages()` and parallel public `tx.message_contexts()`.
Severity enum variants are explicitly projected to numeric values; no Debug-only
metadata assertion is used. Raw text files are client output after that documented
projection; records.json parses them with message ordering and fields preserved.
Error wording/locations are preserved in raw outputs but only load accept/reject is
compared. No nondeterministic IDs, source paths, timing or internal sequence is
compared. The callback prevents incidental randomized native host logs.

## Reproduce from this evidence directory

Use the pinned repository source, locked dependencies, and existing local reference
installation. This package contains sources/inputs/results only, no executables or
build caches. The observation example is temporary source, not a product change.

```sh
ROOT=$PWD
# SOURCE is a local ADD-SP/modsec repository containing the recorded task fork.
git clone --shared --no-checkout "$SOURCE" checkout-before
git -C checkout-before checkout --detach 34482c9ce239322e5d5be15df22922aa3a923cb2
test "$(git -C checkout-before rev-parse HEAD)" = 34482c9ce239322e5d5be15df22922aa3a923cb2
test -z "$(git -C checkout-before status --porcelain)"
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native
cp rust.rs checkout-before/crates/modsec/examples/t2293_observe.rs
(cd checkout-before && CARGO_TARGET_DIR="$ROOT/target-before" cargo build --locked -p modsec --example t2293_observe)
cp target-before/debug/examples/t2293_observe rust-before
# Existing preserved inputs are authoritative; generate.py documents their construction.
python3 run.py "$ROOT/rust-before" before
python3 assert.py
```

`versions.txt` records only allowlisted compiler/library versions, package flags,
resolved reference-library path, official source archive hash, and Cargo.lock hash.
The actual baseline command used CARGO_TARGET_DIR=/workspace/target (shared build
artifacts), followed by preserving the executable privately as rust-before.
Build passed; this measurement did not run workspace tests, Clippy or formatting.
Those checks are not claimed. `build-before.log` is the bounded successful build log.

## AFTER procedure and limits

Repeat Rust only after a concrete author request specifying an exact production
checkpoint. Use another clean disposable checkout of that exact commit and the
same rust.rs client. Keep these physical inputs untouched; run.py checks later input
names/hashes against BEFORE. Run `python3 run.py /path/to/rust-after after` (this
also refreshes native public readout on the identical files). Add explicit new-head
assertion results and combined comparison without overwriting BEFORE records.

Scope is only ordinary local synthetic fruit pass/log; phases 1 and 2, no bodies
attached, no response/logging phase, no chains or macro-severity action values.
Selected audit projection, host log callback content, audit file output, and other
metadata fields are unmeasured, not passed. No source-internal sequence equivalence
or global engine correctness is inferred. No formal corpus or random testing.
