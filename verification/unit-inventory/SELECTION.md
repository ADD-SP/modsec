# UNIT selection and original assertion crosswalk (T-2890)

[中文](SELECTION.zh-CN.md). This is a bounded verification-tool increment, not
an engine change or a claim that §2.2 is met. Base:
`960803a7f41c46230d80b8ed88a07e58c821bc21`. The four component-constructor paths
in #1385 are independent and are not changed or re-certified here.

## Reproduce

```sh
bash verification/unit-inventory/reproduce_selection.sh /tmp/unit-selection
# Pure source/identity calculation; executes NO conversions or fixtures:
python3 verification/unit-inventory/selection_crosswalk.py --output /tmp/unit-selection-only
```

The archive checksum is authenticated before extraction. All 64 fixture files
must equal the existing pinned inventory; the runner is compiled from unchanged
archive sources, against local public v3.0.17. The script also compares all 836
archive implementation/test/header files with the installed reference source,
records compiler/runtime/pkg-config versions, linkage, lockfile/binary hashes,
allowlisted environment and exact commands. No upstream edits or instrumentation.
Only the complete, screened ordinary `phpArgsNames.json` is executed by the
original runner. No held security rows or indeterminate conversion are run.

## Selection is not a registration/execution receipt

The source model reproduces the nonrecursive directory and single-file loader,
`filename:name` map key, lexicographic key iteration and original array-order
vector positions. Each row retains source digest, zero-based ordinal, map key,
vector index, iteration index and original assertion contract. A NUL in a name
uses the YAJL C-string prefix. The default model selects **4336** source
occurrences: **3955 operators + 381 transformations**, not 4329. Static selection
cannot prove that conversions complete or that a process registers/executes rows.
All static receipts are null; actual receipts are joined separately by immutable
identity. Thus it does not invent seven omissions or 4336 actual registrations.

Important runner trap: `:N` is parsed into `m_test_number`, but UNIT never reads
it; `countall` likewise does not suppress evaluation. On the screened benign
file, both the whole-file command and `:2` actually execute **all 13** positions,
with identical ordered receipts. Do not use these flags to try to select a safe
row from a file containing restricted rows. Resources marked SKIP also fall
through to dispatch; this does not remove a source occurrence from the total.

The historic 4329 headline has no authenticated selection identity/command/source
manifest in this evidence. The arithmetic difference of seven is **not** evidence
of which rows were omitted or why. This historical question remains unresolved.
The new crosswalk establishes the pristine selection structure, independently of
that headline; it does not manufacture a historical process receipt.

## Original assertions versus observable behavior

* Operators assert matched `ret`; when capture is enabled or converted expected
  output is nonempty, they also assert output (TX.0 for capture). `re_groups` is
  not loaded/asserted. All 25 original occurrences carrying that field remain
  metadata, not extra passed assertions. The contract preserves the output
  condition without executing conversion just to resolve it.
* Transformations assert **output bytes only**. The runner sets result ret to 1;
  fixture ret is printed diagnostically but is not checked. An adapter must not
  turn that diagnostic into an extra official assertion or a compatibility fail.
* Faithful public adapters can reproduce the relevant checks and observations
  under §5.2 without internal callbacks or original executable receipts for every
  row. Missing original receipts alone are not an instrumentation requirement or
  proof that an adapted test cannot count. Actual held/unreliable results remain
  incomplete; broader transaction/log/state compatibility is not established by
  these component checks.

## Actual benign evidence

`evidence/T2890/paired.jsonl` keeps all 13 unchanged inputs/expectations, both
actual byte strings, exact request/process bytes, assertions, source/selection
identities and original automake receipts. `harness-processes.json` keeps both
selection commands and a normal original-runner command. The latter's eleven
printed expected/actual byte pairs are checked against the paired native actuals.
Both public adapters agree on all 13 actual outputs. The original runner and
both adapters pass **2** original output assertions and fail **11** (ordinals
2–12). All outputs preserve input due to the unchanged generic factory fallback;
these remain shared reference-expectation deviations, **not assertion passes**.
The normal runner's exit is 11. There are 13 unique original execution receipts,
not 26/39 unique tests from repeated commands; 4323 other original occurrences
have no original executable receipt in this increment. No conclusion about their
adapted execution status is inferred from that count.

## Checks and limits

Tests include normal ordering, same-key vector order, nonrecursive enumeration,
empty/missing/bad types, C-string boundary, ignored numeric selector, internal
assertion mapping, full archive KAT, changed archive/manifest rejection,
duplicate/missing identities and incomplete/forged/diagnostic harness receipts.
The real runner/adapters are an additional known-answer execution, not mocks.
Detailed commands, revisions, configuration and outcomes are in
`evidence/T2890/checks.json`. The clean container initially lacked one cached
locked crate; copying only the offline registry index/cache (no target artifacts)
allowed the clean build/reproduction to pass. Its checkout is the assigned base;
the five changed tool files were copied and byte-hashed explicitly. Engine and
adapter Rust sources are unchanged from that base.

No dependency, lockfile, production, Rust, FFI or unsafe source changes. Per-object
§6.4 direct/indirect affected scope is empty: existing reference calls and reviewed
Rust client are invoked unchanged, with the same benign input domain and no
changed contracts, lifetimes or invariants. Dependency-age admission is N/A (no
new/upgraded direct/transitive/build/dev dependency). No final coverage threshold
or full-suite completion is claimed. Gaps remain open for independent review.
