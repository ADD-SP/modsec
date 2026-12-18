# T-2859 synthetic persistent-member evidence

## Provenance and safe scope

Discovery baseline: `24d73d9730f3d96bb6293a319bbc9e3005220505`.
Engine implementation tested: `e64edd36733125ba2d394cf2ba1f7340181c74e4`.
Follow-up `fe7d89f715c3ac03e1999a8ead5632f0ec64ecc6` adds one chain
test and evidence/docs only; production sources are identical.
This report is an author observation, not independent Gap closure.

Public sources #1376 and #1382 identify SESSION assignment stage failures and
unbound GLOBAL set-to-one failures. Only ordinary synthetic fruit rules were
executed here. No original official fixtures or expectations were edited, no
adapter changes, instrumentation, external traffic, scripts or invalid native
paths. The native probe is reused from the existing T-2239 public-API probe;
the Rust client uses Engine::load and ordinary transaction stage APIs.
Reference version/runtime and pristine archive digest are in versions.txt and
raw/native.stderr. Native storage is the image's ordinary in-memory backend.

## Inputs and observations

`cases/*.conf` are complete raw/minimal synthetic rules; `inputs.tsv` records
POST, GET, POST in order on each reused ruleset. Native process per case avoids
cross-case backing-store contamination. Five original synthetic cases have
raw/rust-before.tsv on the discovery baseline; the two additional chain controls
were added after implementation and are not claimed as before observations.

Before: SESSION loads, then errors with InvalidName("SESSION.color") or
InvalidMacro("SESSION.color"); GLOBAL dynamic-name and set-to-one actions load,
then error with InvalidSetVar. Follow-on stages return PreviousExecutionFailed.
Native instead completes and exposes color=pear, number=2 then 4, shape=round;
GLOBAL set-to-one reads flag=1, and deletion reads missing. Native SESSION and
GLOBAL retain state across the GET between POST transactions.

After: all seven cases load and complete all stages. The two implementations
agree on 21 ordered transactions and 105 stage readbacks, including chain
member visibility and absence of duplicate relative updates. The source rule
and match context determine the result; production code has no fixture names,
rule IDs or expected-value matching.

Commands (repository root):

```sh
bash verification/gaps/evidence/T-2859/run.sh
python3 verification/gaps/evidence/T-2859/check.py
cargo test -p modsec --test collection_state --locked
cargo test -p modsec --lib --locked
cargo run -p modsec --example three_transactions --locked
cargo clippy -p modsec --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
cargo +nightly fmt --manifest-path verification/gaps/evidence/T-2859/client/Cargo.toml -- --check
```

`check.py` verifies exact known-answer data, stage completion and load results;
it rejects deliberately wrong data, missing execution and a false load result.
It is a narrow fixture assertion script, not a general differential adapter.
Input digests are in inputs.sha256. Raw output is not normalized except the
checker maps native return 1 to Rust Continue for these known non-disruptive
fixtures. Logs retain rule IDs, phases, transaction order and data. Native
debug/audit/server-log equivalence beyond retained rule messages is not claimed.

## Checks and exact revisions

- e64edd36733125ba2d394cf2ba1f7340181c74e4: clean affected locked library
  build passed in clean=true scratch container (base checkout plus exact crates
  diff, no shared sccache/preheat); patch SHA-256
  bd16475352bd4d62d3468e6cd3dd163a31b406b2eda46ee07c5601d4b5f3508a.
  Artifact 48929101-1ec1-4169-adc8-f1d8962f69e0.
- Same revision: job-0000000000004958, library tests 336 passed, collection
  regressions 119 passed, §2.1 example passed, affected all-target Clippy
  -D warnings passed, nightly workspace fmt passed. Each command has a separate
  archived log in the job. Inherited Cargo settings retained.
- fe7d89f715c3ac03e1999a8ead5632f0ec64ecc6: new grouped chain regression and
  the other three new persistent-assignment tests passed (4 tests selected).
  Full collection suite then passed (120 tests), all-target Clippy -D warnings,
  nightly workspace/client fmt and paired checker (including three fault
  controls) passed. Engine checks above remain applicable because production
  sources did not change.
- Earlier local failures (empty GLOBAL deletion and duplicate chain dispatch)
  were fixed before the implementation commit; all existing assertions retained.
- Workspace-wide/integrated official REG reruns are left to independent
  integration verification; no full-suite or full-compatibility claim.
- No root dependency additions/upgrades. The isolated replay lock uses only
  versions already in Cargo.lock; no new third-party admission under §6.2.

## Design, error and unsafe scope

A single safe persistent-assignment helper replaces duplicated GLOBAL action
paths. It evaluates dynamic member names at execution, supports set/delete/
set-to-one and decimal-prefix arithmetic, and uses a distinct UnboundSession
storage key to avoid SESSION/GLOBAL/RESOURCE aliases. SESSION storage is shared
with the reusable backing store, not TX. Collection errors now retain a typed
CollectionError and implement Error::source rather than losing the cause in
a string. NumericOverflow is returned before mutating the overflowing member.

No new/modified unsafe blocks, functions or impls. Direct touched functions are
safe collection member CRUD, macro expansion, compiler admission and evaluator
dispatch. Indirect scope for independent §6.4 assessment: the newly admitted
literal SESSION selector enters the existing operator dispatch, including
detector::detect_sqli/detect_xss and TransactionState::lookup_geo /
GeoDatabase::lookup, and the existing regex safe wrapper. The geo handle's
existing Send/Sync and destructor contracts are unchanged. No allocator,
pointer, lifetime, generic bound or ABI changes. Safety assessment is requested;
this author report is not its conclusion.

## Limits and Gap state

See ../../T-2859-persistent-assignments.md and bilingual user docs. No setsid,
keyed SESSION namespaces, SESSION enumeration/count/regex behavior, non-UTF-8
member names, empty member compatibility or WebAppId namespace isolation claimed.
Native signed-overflow paths were not executed; Rust returns a typed error.
No instrumentation or unsafe native fault probes. No Gap self-closure.
