# URL-encoded argument status

`URLENCODED_ERROR` is a transaction-local scalar containing ASCII `0` or `1`.
It starts at `0`; malformed percent escapes in query **values** set it to `1`.
URI fragments and path bytes are excluded. When URLENCODED form-body processing
runs at phase 2 (including body access Off), malformed value escapes can also set it. A later
valid field never clears it, and another transaction starts independently.

This follows measured v3.0.17 behavior: malformed names alone do **not** set the
marker (the native value decoder replaces the name decoder's error counter).
Valid escapes are inspected once, including `%25`, `%00`, and non-UTF8 bytes.
Argument values and decoder behavior are otherwise unchanged.

Use the bare scalar in rules, `&URLENCODED_ERROR` for its count (one), or
`%{URLENCODED_ERROR}` in retained text and assignments. Keyed/pattern scalar
selectors are rejected, rather than treated as empty collections.
`Transaction::readback(b"URLENCODED_ERROR")` returns its current value without
running a phase. `RequestVariables` can resolve query-only status with the
default `&` separator; use transaction readback for configured separators and
phase-2 state.

```apache
SecRequestBodyAccess On
SecRule URLENCODED_ERROR "@eq 1" "id:281401,phase:2,pass,log,msg:'form status %{URLENCODED_ERROR}'"
```

Scope: ordinary query and existing form processing. Body access Off
still updates the marker, without evaluating phase-2 rules. Other processor
types do not inspect form encoding. Existing body-limit,
processor-selection and host-input contracts are unchanged; rejected/partial
body-limit combinations and forced processor changes are not established by
this compatibility report. AUTH_TYPE, REMOTE_USER, OUTBOUND_DATA_ERROR, action,
mode, GEO, and argument-selector gaps are outside this change. The original Gap
remains open pending independent verification; complete diagnostic-log parity
is not claimed. See `verification/urlencoded-error/REPORT.md`.
