# Transaction readback

`Transaction::readback` synchronously reads an explicitly selected `TX`, `ARGS`, `ARGS_GET`, `ARGS_POST`, or `REQUEST_HEADERS` value without running a phase or mutating the transaction. Unsupported selectors return `TransactionReadError`; supported but absent selections return `None`, while an empty collection is `Some(vec![])`. Values retain byte data and collection order/multiplicity; keys are preserved as bytes. Names are ASCII-case-insensitive.

`ARGS_POST` and combined `ARGS` include the body arguments once the request-body phase has processed a supported body. Before then, body-only arguments are not available; readback does not trigger parsing. Request-backed selectors remain available throughout transaction lifetime. `tx_get` remains available for convenient scalar TX lookup.

The API currently exposes collection selectors only; it does not expose the full ModSecurity variable catalog or scalar aliases. Collection ordering follows source ordering (query entries followed by processed body entries for `ARGS`).
