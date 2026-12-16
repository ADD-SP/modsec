# TX-WHOLE-READBACK-001

- Category/status: functionality gap / implemented; Rust regression retained.
- Scope: ordinary synthetic `TX` labels; host whole-collection projection.
- Found at: `aaa85f17d4538720bc97250d400c85d6725153d8`.
- Initial Rust observation: bare `TX` returned `UnsupportedSelector([84, 88])`; minimized reproducer is an empty `SecRuleEngine On` ruleset, a `Request::new("GET")` transaction, then `readback(b"TX")`.
- Resolution: bare `TX` returns normalized lowercase ASCII keyed `VariableValue`s in deterministic lexicographic key order. Values remain byte-exact; case-insensitive overwrite replaces prior value. `TX:name` remains keyed lookup. This is a Rust host projection contract, not an asserted native enumeration ordering/API.
- Permanent regression: `crates/modsec/tests/transaction_readback.rs::whole_tx_readback_projects_all_assigned_labels_as_normalized_keyed_bytes`.
- Deletion boundary: the current safe public Rust API provides TX assignment (`tx_set`) and readback, but no TX-label deletion operation. Tests distinguish an assigned empty value from a fresh transaction's absent label; stale-label deletion is explicitly out of scope and is not claimed.

## Native reference evidence and limits

Unmodified installed ModSecurity v3.0.17 public C++ API was tested with synthetic labels. `evidence/tx-readback/native.cpp` assigns `TX.fruit=apple` in phase 1, reads it in phase 2, overwrites it to `pear`, and has a later phase-2 rule observe `pear` and deny. This establishes ordinary assigned labels and overwrite effects are visible to later native phases on shared transaction input. It does **not** establish a host API for enumerating the whole TX collection, its ordering/key normalization, empty-vs-absent representation, or byte storage: no equivalent public host enumeration was exercised. Do not infer native Rust API shape/order from this observation.

Reproduction in the supplied environment:

```sh
pkg-config --modversion modsecurity # 3.0.17
g++ -std=c++17 verification/gaps/evidence/tx-readback/native.cpp -o /tmp/tx-readback $(pkg-config --cflags --libs modsecurity)
/tmp/tx-readback
# phase2-assignment-visible=1
```

This source-only benign local client sends no traffic. Rules load successfully and public phase methods produce the expected later-phase intervention. No instrumentation or patch was used. Evidence covers only this synthetic label sequence.
