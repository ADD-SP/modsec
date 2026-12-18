# Ordinary UNIT residual component support

The `verification-components` feature exposes
`ByteRange::initialize_component(&[u8])`. It returns the actual matcher and a
separate typed initialization result. Use `ByteRange::parse` for production:
malformed parameters still fail rule loading. After an error, completed items
remain in the component table; the failing and later items are not inserted.
Empty input never matches; a zero table matches every nonempty input.

`@geoLookup` accepts and ignores its operand, as v3.0.17 does; it does not
expand the operand into a lookup address. Lookup still uses the selected input
value and the configured local database. Without a database it is a nonmatch.
The change does not add hostname resolution, network access, or database setup.

Only four previously unpaired ordinary UNIT positions are replayed by:

```sh
verification/unit-replay/reproduce_residual_operators.sh /tmp/unit-residuals
```

The selector authenticates the two unchanged source files and exact records
against T2844, preserves the original expectations and raw source bytes, and
records actual public-API observations from both implementations. It never runs
the prior 3,939 paired positions. Native failed initialization is recorded
separately from subsequent evaluation of its defined initialized table.
Original NUL strings are truncated by the upstream UNIT loader before conversion;
the engine byte API itself does not truncate NUL.

Twelve security-language operator/regex positions stay held; no original input
is replaced by a synthetic case. Separate inert KATs/fault controls are not added
to official counts. Initialization admission and component booleans are distinct;
this is not a complete stage/log/state compatibility claim. See
`verification/gaps/UNIT-RESIDUAL-PUBLIC-API-001.json` for the open review record.
