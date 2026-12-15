# Query collection readback

After request headers are processed, `Transaction::readback(b"ARGS_GET")` exposes query arguments grouped by argument name: each name's members remain in their original within-name order, and groups follow the first occurrence of each name. This is a host-visible projection; it does not reorder the request's stored input. A keyed selector such as `ARGS_GET:fruit` remains a separate operation.

This behavior is grounded in the scoped v3.0.17 comparison in [gap ARGS-BARE-GROUPING-001](verification/gaps/ARGS-BARE-GROUPING-001.md). It does not assert a universal order for all ModSecurity collections or internal storage.
