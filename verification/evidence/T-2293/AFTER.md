# T-2293 combined author-participating evidence

This is author-participating design evidence, not independent verification, review,
acceptance, or Safety evidence. Product source remained untouched.

BEFORE actual task fork: `34482c9ce239322e5d5be15df22922aa3a923cb2`.
AFTER requested exact checkpoint: `ff10853561a55c7d198bbbd4e310576c8c10c710`.
AFTER used a clean detached local shared clone, verified exact HEAD and clean tracked
source before adding the unchanged, untracked public observation client.

## Observations vs assertions

All 226 preserved configurations were measured again using both public clients,
reading the same physical restored inputs on each engine. SHA256 dictionaries from
BEFORE and AFTER match exactly. The preceding turn's /tmp directory was not present
in the resumed workspace: inputs and clients were recovered from immutable BEFORE
source artifact `075c9357-2878-44b7-b5f8-083e5dcfc506`, whose archive hash was
verified as `a0cd4ba098b6120dd1a5f09b5632f4bd5fd31ee3f26f964a4c6783bf83f4ad35`.
Thus bytes and names are identical, but inode/physical-file continuity across turns
cannot be claimed. No generator was rerun, no rules replaced with similar rules.

* Actual native public records did not change on any input.
* Actual Rust records changed only for `26_rule.conf` and `26_action.conf`: explicit
  severity `-1` now rejects at load, agreeing with v3.0.17. The diagnostic is retained
  in raw records, not compared literally.
* Labels, case aliases, 0..7, accepted numeric 8, ordinary invalid BANANA, default
  contexts and phase ordering remain as measured BEFORE. Numeric 8 is accepted by
  both, not treated as invalid merely because named levels range 0..7.
* No AFTER load mismatch and no message mismatch after the explicitly additional
  absent-as-zero projection. There remain 54 exact record differences due to native
  severity 0 versus Rust public None on omitted severity; NOT declared exact equality.
* Known-answer assertions improve from 450/452 to 452/452. Comparator controls accept
  identity and detect changed severity, phase, message, and load. Assertions are
  distinct from actual records. These are client assertions, not workspace test runs.

`comparison.json`, `before/records.json`, `after/records.json`, all per-client raw
text, and separate `*/assertions.json` retain observations and checks. `README.md`
records original protocol, supported contexts, normalization, and scope exclusions.

## Exact AFTER reproduction

Run in the extracted evidence directory, using local source containing checkpoint:

```sh
ROOT=$PWD
SOURCE=/workspace
git clone --shared --no-checkout "$SOURCE" checkout-after
git -C checkout-after checkout --detach ff10853561a55c7d198bbbd4e310576c8c10c710
test "$(git -C checkout-after rev-parse HEAD)" = ff10853561a55c7d198bbbd4e310576c8c10c710
test -z "$(git -C checkout-after status --porcelain)"
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native
cp rust.rs checkout-after/crates/modsec/examples/t2293_observe.rs
(cd checkout-after && CARGO_TARGET_DIR="$ROOT/target-after" cargo build --locked -p modsec --example t2293_observe)
cp target-after/debug/examples/t2293_observe rust-after
python3 run.py "$ROOT/rust-after" after
python3 assert-after.py
python3 compare.py
```

Actual AFTER build used CARGO_TARGET_DIR=/workspace/target, locked dependencies;
`build-after.log` retains successful build. Native build also passed. No workspace
tests, Clippy, formatting, coverage, dependency admission or Safety checks were
performed or claimed by this evidence task. Allowlisted versions, package flags,
reference path/hash and lock hash are in `versions-after.txt`; no environment dump.

All work was local synthetic fruit pass/log via ordinary public APIs, with no traffic,
intervention calls, instrumentation, audit destinations or system-time observation.
Host log delivery, audit serialization, other metadata, response/logging phases,
chains and macro-valued severity actions remain unmeasured. Phase ordering here
means observed message contexts, not equivalence of internal execution sequences.
