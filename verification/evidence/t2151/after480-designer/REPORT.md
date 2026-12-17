# T-2151 participating-author BEFORE evidence

This is my direct measurement as participating Engineering Designer, NOT independent verification, review, Safety evidence or acceptance. Product source was untouched. Endpoint: task workspace.base `d0797e29701d72374e6b1fddef128191574164eb`, verified by `get_task` and clean local disposable checkout `/tmp/t2151-pairs/before` (initial and final `git status --porcelain` empty). No public counterexample PR was cited in this assignment. All inputs are finite ordinary synthetic fruit-label pass/log rules and three local transactions; no network, intervention API, instrumentation, corpus or security testing.

## What was actually run

28 shared physical `.conf` files; both separately compiled clients open those exact paths plus the exact same `transactions.txt`, which contains GET /apple, POST /pear, GET /apple, all version 1.1. Rules loaded once per file, then three independent transactions on that same rules object. New process/rules object per file prevents collection state from leaking between files. Public C++ `RulesSet::loadFromUri`, `Transaction::processURI(uri,method,version)`, `processRequestHeaders`, `tx.m_rulesMessages`; Rust `Engine.load`, `Request::with_uri`, `process_request_headers`, `tx.messages()`. No intervention calls. Rule identity is associated through unique message labels within each file and preserved source IDs; order and transaction index are retained. No internal C++ state was read. `stderr` contains installed runtime version only (Rust stderr empty).

Reference: installed unmodified `/usr/local` public v3.0.17 via `pkg-config modsecurity`; runtime `ModSecurity v3.0.17 (Linux)`. Published source archive checksum matches mission appendix A. Full allowlisted compiler versions, linker settings and resolved library are in `records/environment-allowlist.txt`. No full environment/cache/credentials collected. No modification or instrumentation of reference source/library. The optional-components build matrix was not independently rebuilt; measured behavior applies to the installed build identified here.

Initial actual commands (all outputs saved under records):

```sh
root=/tmp/t2151-pairs
git clone --shared --no-checkout /workspace "$root/before"
git -C "$root/before" checkout --detach d0797e29701d72374e6b1fddef128191574164eb
c++ -std=c++17 "$root/client/reference.cc" $(pkg-config --cflags --libs modsecurity) -o "$root/reference"
CARGO_TARGET_DIR="$root/target" cargo build --offline --manifest-path "$root/client/Cargo.toml"
# For every shared rules/*.conf (including subsequently added discriminating controls):
"$root/reference" "$root/rules/core-separate-apple.conf" "$root/transactions.txt"
"$root/target/debug/t2151-public-pair" "$root/rules/core-separate-apple.conf" "$root/transactions.txt"
python3 "$root/normalize.py"
```

Initial external-client dependency resolution was offline, generated preserved `client/Cargo.lock`, and did not edit the product lock or product source. Reproduction now uses that generated lock with `--locked`. Routine product build/test/Clippy/fmt were NOT run by me: I own comparison only; the author owns product tests. Separate client build results: C++ build passed, Rust debug offline build passed, all 56 client executions exited zero. A zero process exit includes printed load/runtime rejections and is NOT an assertion of successful transaction execution.

## Findings

* Baseline accepts the ordinary positive control, emits its one ordered pear log record in each transaction, and matches reference there. All 25 files containing setrsc reject at load with typed `LoadError` kind `Unsupported`, message `unsupported action setrsc` (exact Debug representation retained). Reference accepts 23 of those, rejects missing argument and quoted empty argument. Thus the latter have matching rejection outcome but not equivalent supported scope.
* Reference accepts unquoted `apple`, changed label `quince`, quoted `'apple'`, `apple:pear`, `apple=pear`, and TX-driven `%{TX.label}`. This is finite measured grammar, NOT a general grammar claim.
* Separate `setrsc:apple` statement followed by later `setvar:RESOURCE.fruit=pear` makes later dictionary macro `RESOURCE.fruit` read pear and `RESOURCE:fruit @streq pear` emit its rule message. Changed label quince works too.
* Same-rule order differs: setvar writes the **previous binding**, logdata in that rule sees that previous binding, then setrsc changes the binding used by following statements. `core-deferred-write` first binds apple, writes pear, then one rule with `setrsc:quince,setvar:RESOURCE.fruit=plum`. Its logdata reads plum; following quince read is empty; returning to apple reads plum. This discriminates old versus new key without internal instrumentation.
* A predicate on the previous apple value pear fires, its same-rule logdata reads pear, and its `setrsc:quince` affects the following statement (empty quince value).
* Rebinding apple→quince gives empty quince on first transaction; write plum; returning apple reads pear and returning quince reads plum. Shared rules object retains those records across fresh transactions, **but fresh transactions do not inherit a binding**: earlier unbound probes remain empty, while rebinding apple on the second transaction finds pear.
* TX value control: set TX.label=apple, bind from `%{TX.label}`, later write pear; set TX.label=quince, bind again: empty; return literal apple: pear. This observes runtime key selection, not literal `%{TX.label}` storage.
* Public SecLang bare `%{RESOURCE}` and `%{RESOURCE.KEY}` probes remain empty on reference, even after explicit binding. Bare RESOURCE `@streq apple` does not emit a message. These probes do NOT expose the internal scalar member that setrsc may update; do not claim all internal state is empty or equate binding with visible key value.
* In the exploratory concatenated `key=%{RESOURCE};fruit=%{RESOURCE.fruit}` data probe, reference returns `key=` only, stopping after the empty macro. Therefore standalone single-macro dictionary probes were added and are the discriminating evidence. Preserve the exploratory outputs, but do not infer missing dictionary storage from the truncated concatenated output.
* Out-of-scope baseline observations explicitly retained: `core-unbound` loads but Rust returns `State(InvalidSetVar(...))` at runtime whereas reference continues and unbound reads remain empty. Exploratory bare RESOURCE macro causes Rust `State(InvalidMacro("RESOURCE"))`. These are not fixed or hidden by this evidence. The `core-*` setrsc files avoid bare and KEY macros so a literal setrsc implementation can be compared without that separate unsupported-selector behavior.

## Raw data, normalization and assertions

`records/reference-*.txt` and `before-*.txt` preserve ordered load outcomes, stage results and messages. `records/normalized.json` maps reference URI=1/headers=1 and Rust Ok(Continue) to headers=continue, leaves other error text unchanged, and preserves messages, data, order and transaction identity. No timestamps, random IDs or addresses were emitted, so none needed redaction or normalization. Exact error text is retained but excluded from load-outcome equivalence in `comparison-before.tsv`. Header-stage results are observed; request body, response stages, audit sink and other lifetime APIs are outside this bounded study.

`assertions-before.json`: 15 explicit evidence/control assertions passed; these assert the measurements summarized above, NOT product compatibility. `comparison-before.tsv` separately reports observable comparisons. Positive control and the two common load rejections match at the normalized outcome level; remaining 25 file-level observations differ. No general compatibility claim.

## Reproduce, preserve, AFTER

Extract the source-only archive anywhere. Preserve these exact files; do not regenerate rules for AFTER. `inputs.sha256` fixes clients, transactions and physical rules. Source-only archive excludes binaries, target directories, source checkout and caches. It includes generated lock, client sources, inputs, reproduction scripts, report and screened raw/normalized records.

```sh
cd /tmp/t2151-pairs
sha256sum -c inputs.sha256
# A clean checkout of exact task base must be supplied; source never modified:
python3 reproduce.py --source /path/to/clean/base --label rerunbefore --reference
# On concrete production checkpoint request, clean checkout exact full SHA:
python3 reproduce.py --source /path/to/clean/exact/head --label after
python3 normalize.py
```

`reproduce.py` compiles the SAME preserved Rust source against the selected source checkout, uses locked offline dependencies, and opens the SAME physical rules and transaction file. Reference can be recompiled with `--reference` if independent reproduction is needed; the intended AFTER reuses already observed reference on unchanged inputs. Initial historical raw records remain intact when label differs. The files and checkout are physically preserved at `/tmp/t2151-pairs`; request AFTER with exact checkpoint SHA. No polling or duplicate independent measurement.

### Adapter correction before freezing BEFORE

The first exploratory Rust client did not explicitly attach the input protocol (none of these rules observes REQUEST_PROTOCOL). Before freezing evidence, I corrected it to consume transaction column three through `Request::with_protocol("HTTP/" + version)`, rebuilt with `--offline --locked` (passed), and reran all 28 Rust observations (all exited zero; normalization and 15 evidence assertions passed). Current top-level `before-*` records are from that corrected client. Original Rust observations remain under `records/exploratory-v0/`, not used in the final comparison. Reference already consumed this field and was not rerun for this adapter-only correction. This is the only measurement rerun, for correcting the adapter, not for packaging. Frozen clients and inputs for AFTER are the corrected version in `inputs.sha256`.
