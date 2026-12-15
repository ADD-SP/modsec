# Repeated keyed query argument order

The v3.0.17 comparison for synthetic query arguments found that a keyed ordinary query lookup (`ARGS_GET:fruit`) enumerates duplicate values in reverse query-arrival order. Bare `ARGS_GET` is not a globally reversed collection: repeated-only queries retain arrival order, while a mixed-name query can group members by key. Different-name samples retained their measured host iteration order. Accordingly the Rust public keyed readback reverses only a selected query member list; bare collection order and the caller's raw URI/input are unchanged. Single, absent, swapped-value and fresh-transaction controls were included.

Evidence: native operator/retained-metadata comparison artifact `b2b9ef60-4be7-4b12-bb97-5cfc696b4aa4`, SHA-256 `a33b17ab2d0e4d769765a6feab6b35a146e86df4f99a44942998b12716ba4883`. Its isolated reproduction script exercises one TX assignment statement and a read-only follow-up rule. The artifact reports 24 fresh transactions and no intervention. This is scoped empirical evidence, not a universal claim about bare host container iteration, two-assignment interactions, or other argument families. The original T1169 fixture was not available during this change.

Regression: `cargo test -p modsec --test transaction_readback --locked`.
