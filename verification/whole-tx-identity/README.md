# Whole-TX name/value identity — T-2507

Base under test: `0a7cd9eeb307cdb8bad42d6b9e9ba3a10496445c`.
Public finding: PR #1201 comment 7817216874 (integrated version
366a511c5df12be54ee81fcb3d5a482d6bc8ca6e). The inaccessible earlier artifact
is not used as fresh evidence: public.conf reconstructs the public observation,
and both clients execute that same physical input. No adapter projection is
involved: native public rule messages and its subsequent keyed echo rule
confirm the actual matched-action effect. Rust additionally checks tx_get.

## Result and cause

Lexical BTreeMap traversal accidentally agreed with the old citrus/fig fixture.
Native TX uses InMemoryPerProcess: constructor reserves 1000; MyHash sums
lowercased bytes; MyEqual is case-insensitive; updates preserve map position;
resolveMultiMatches("") inserts each map item at the front of the results.
On this GCC 14/libstdc++ runtime the initial reserve is 1031 buckets. Thus
noncolliding names follow creation order, but colliding names remain grouped
at their bucket's creation position. It is neither a lexical sort nor always
insertion order. The lime/mile anagram case with an intervening fig distinguishes
those hypotheses. Reversing the public pair reverses the observable echo;
updating preserves position; deletion/recreation creates a new position.

The fix retains separate native-order names while preserving sorted public
readback and regex-selected TX behavior. All write/remove paths keep that
metadata in sync. Standalone whole-TX evaluation snapshots native-order values,
so matched actions and final retained logdata agree. No rule IDs or fruit labels
are recognized in production code. No dependencies or unsafe/FFI objects change,
directly or indirectly; safe owned state and safe evaluation only.

## Reproduction

```sh
g++ -std=c++17 verification/whole-tx-identity/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2507-native
for f in verification/whole-tx-identity/*.conf; do
  /tmp/t2507-native text "$f" > "${f%.conf}.native.out" 2> "${f%.conf}.native.stderr"
done
cargo test -p modsec --locked --test label_semantics whole_tx -- --nocapture
```

before.out is the new regression against the unmodified base production files
(exit 101, TX:plum|guava, missing echo message); after.out includes all five
whole_tx tests (exit 0). Native outputs preserve POST/GET/POST, load acceptance,
phase returns, no interventions, ordered message IDs, messages and data.
All native configurations load 3 rules. No normalization is applied.
Native stderr warnings are preserved. Prior multiple/repeated/single/empty and
fruit/boundary fixtures are retained unchanged and included in Rust checks.

Environment: pkg-config/runtime ModSecurity 3.0.17; unmodified Appendix A
archive SHA256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50;
g++ Debian 14.2.0-19; rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1.
Inherited Cargo target configuration, no RUSTFLAGS override. Source reading:
/opt/modsecurity-3.0.17/src/collection/backend/in_memory-per_process.{cc,h}.
No instrumentation, official cases, external traffic or security tests.

Limits: finite ordinary ASCII literal fruit assignments, standalone whole-TX,
small collection within initial reserve; no portability guarantee for other
C++ standard libraries, rehash beyond 1031 live names, expiry, capture/chain or
regex-selected TX ordering. No complete whole-TX compatibility claim. The gap
remains open for independent integrated confirmation; larger/other semantics
are not silently claimed verified.
