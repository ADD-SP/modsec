# Request-header macros in RESOURCE `initcol`

`initcol:resource` accepts a keyed request-header macro as its binding value. For example:

```apache
SecAction "id:900095,phase:1,initcol:resource=%{REQUEST_HEADERS:X-Bucket},pass,nolog"
```

The keyed selector is resolved through the request-variable resolver. Colon and dot selectors are accepted, and the `REQUEST_HEADERS` family name is case-insensitive. Repeated matching headers select the last value, consistent with the observed v3.0.17 behavior for this path. Literal and TX resource keys are unchanged.

**Known compatibility gap:** v3.0.17 accepts an empty selected value as the empty RESOURCE key. The current Rust collection binding rejects empty keys, so a setvar targeting RESOURCE fails for a missing or empty header. Supporting this fully requires changing the existing empty-key binding contract and is not included in this scoped implementation. See PR #1031 and its linked matched conformance evidence; no full compatibility claim is made.

These notes cover only ordinary synthetic labels and the `initcol:resource` selector path. They do not specify other macro contexts or header ordering generally.
