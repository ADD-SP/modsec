# T-2480 ordinary whole TX evidence

Only isolated local ordinary fruit pass/log rules execute, through public Rust
and unmodified released ModSecurity 3.0.17 APIs. No instrumentation, traffic,
real policies, official driver or CRS execution.

## Reproduce

From repository root, with inherited Cargo flags:

```sh
pkg-config --modversion modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz
g++ -std=c++17 verification/whole-tx/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/whole-tx-native
/tmp/whole-tx-native text verification/whole-tx/fruit.conf > /tmp/native.out 2> /tmp/native.stderr
/tmp/whole-tx-native text verification/whole-tx/boundary.conf > /tmp/boundary.out 2> /tmp/boundary.stderr
cargo test -p modsec --locked --test label_semantics whole_tx -- --nocapture
```

Archive digest:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
pkg-config and runtime both report 3.0.17. Compiler: g++ system compiler;
Rust 1.100.1 (20ddd0171), nightly Cargo 1.102.0-nightly (7eba9fe95).
Original source read only: /opt/modsecurity-3.0.17/src/variables/tx.h,
Tx_NoDictElement::evaluate selects all stored values via resolveMultiMatches.

Native raw stdout and stderr are retained without normalization. Transaction
runs are ordered POST, GET, POST. Compare message IDs, text, data and intervention;
ignore nondeterministic native IDs/time and internal source/ref diagnostics.
Each transaction remains distinct by its run position. Native phase return 1
corresponds to successful Rust Continue, with no disruptive intervention.

`before.out` runs the permanent fruit regression with production sources
from 4a914e569be0ed95c06d3b87ed7e23e433d6fdd9 and demonstrates the load rejection.
After implementation, fruit outputs are [248002,248003,248005,248006,248007],
[248008], [248002,248003,248005,248006,248007], with pear/guava matched
names and values, subsequent melon readback and three keys.
Native output agrees. Boundary fixture covers empty selection (including negated
regex and unconditional predicates), transformed value/case-insensitive TX spelling,
and unchanged source bytes. Error regressions retain malformed TX/action rejection.

Design: no generated lexer/parser changes are needed; Logos/PEG already represent
the bare identifier. Compiler admission chooses explicit whole selection rather
than manufacturing a key regex. Shared evaluation snapshots transaction values.
Keyed TX remains a separate condition; regex selection remains Some(regex) and
retains its prior aggregation. Whole selection applies negation per value before
aggregation, so absence never matches.

No dependency/lockfile changes. No new public API; private condition docs updated.
§6.4 inventory: no added/modified unsafe blocks, functions, impls, contracts or
project-owned FFI wrappers. Indirect byte-operator/transformation/capture/action
calls use the same owned candidate snapshot and values already reachable through
TX:/.*/. No borrowed-data lifetime, Send/Sync, native-wrapper argument or invariant
change is identified. This scope assessment is not a Safety proof.
Limits are listed in docs/whole-tx-target.md and gap T2480-001; no complete
compatibility or official-suite coverage claim.
