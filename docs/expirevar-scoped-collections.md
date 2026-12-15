# Scoped `expirevar` for GLOBAL and RESOURCE

The evaluator applies expiry to the existing bound member in GLOBAL and RESOURCE stores. Expiry is member-scoped: other members in the same binding and identical member names in a different binding are unaffected. An expiry of zero removes the member immediately. Existing IP expiry and typed errors for invalid durations remain unchanged.

The native v3.0.17 measurement is preserved under [`verification/gaps/evidence/T-1209-native/`](../verification/gaps/evidence/T-1209-native/). It uses harmless synthetic fruit labels and local public API calls only. The report and raw records show a positive two-second expiry visible to an immediate subsequent rule and absent in later same-transaction and fresh-transaction reads after a natural 4.2-second wait; no-expiry and distinct-binding controls persist. Earlier/later writes and zero/omitted values are also recorded. This is a participating Designer's native-only evidence, not an independent paired Rust/native verdict. Wall-clock observations are deliberately not encoded as fragile timed tests; deterministic engine coverage exercises store expiry and scope.

Reproduce the retained native half in the supplied reference image from the evidence directory with `./reproduce.sh`. For engine regression checks run `cargo test -p modsec --lib --locked`.

