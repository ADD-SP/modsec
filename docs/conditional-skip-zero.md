# Conditional `skip:0` behavior

The engine accepts `skip:0` on both a conditional `SecRule` and standalone `SecAction`. A zero count is a no-op: following rules remain eligible. Positive counts retain normal ordered rule-sequence semantics, including transaction-local carry across phases. Missing, nonnumeric, signed, decimal, and out-of-range values remain load errors. `verification/T1892/conditional_zero.conf` is a benign fruit-label regression fixture; its paired native/Rust replay uses the same file and public APIs. The historical comparison and the follow-up reproduction are separate observations; see `verification/T1892/README.md` and `historical-counterexample.md`.

This is a scoped compatibility result, not a claim about all skip forms, chains, or rule behavior.
