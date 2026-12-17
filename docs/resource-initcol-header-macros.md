# Request-header macros in RESOURCE `initcol`

`initcol:resource` accepts a keyed request-header macro as its binding value. For example:

```apache
SecAction "id:900095,phase:1,initcol:resource=%{REQUEST_HEADERS:X-Bucket},pass,nolog"
```

The keyed selector is resolved through the request-variable resolver. Colon and dot selectors are accepted, and the `REQUEST_HEADERS` family name is case-insensitive. Repeated matching headers select the last value, consistent with the observed v3.0.17 behavior for this path. Literal and TX resource keys are unchanged.

Empty selected values are accepted as the empty rule-selected RESOURCE key. Ordinary rule assignments, expiry updates, and member clears use the internal rule-key path; the public host `bind_resource("")` validation remains strict. Missing and explicitly empty headers therefore address the same empty key. Cross-transaction visibility for assignment and clear is covered by focused regressions.

The clear-path interaction was reported in public PR comment #7795102242: a clear through an empty key previously returned `InvalidCollectionKey`. The fix routes rule clear through the same internal keyed binding used by rule assignment, without relaxing host validation. A permanent regression writes `plum` through a missing-header-selected key, clears it in a later transaction, then verifies a later read no longer matches. A matched source-built native AFTER run reports 70/70 ordered message and phase pairs across the documented finite fixtures; see the [gap record](../verification/gaps/DYNAMIC-INITCOL-RESOURCE-MACRO-001/README.md) for exact revision, provenance, and limitations. This does not claim unmeasured combinations or general compatibility.

These notes cover only ordinary synthetic labels and the `initcol:resource` selector path. They do not specify other macro contexts or header ordering generally. See the [scoped evidence record](../verification/gaps/DYNAMIC-INITCOL-RESOURCE-MACRO-001/README.md) for commands, observations and limitations.
