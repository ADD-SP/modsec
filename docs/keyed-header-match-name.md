# Keyed header match-name behavior

For a direct keyed `REQUEST_HEADERS` or `RESPONSE_HEADERS` match, lookup remains case-insensitive, while `MATCHED_VAR_NAME` reports the retained physical header name spelling (for example, target `REQUEST_HEADERS:x-fruit-stand` matching `X-Fruit-Stand: apple` reports `REQUEST_HEADERS:X-Fruit-Stand`). This change is limited to direct keyed match context; it does not affect unkeyed traversal, macro interpolation priority, or host header representation.

The regression target covers request and response keyed lookups, exact candidate bytes in `logdata`, absent/nonmatching controls, and duplicate mixed-case entries in either order. The matching physical entry is retained as the match candidate; the direct keyed name follows that entry’s spelling. These assertions do not change scalar keyed lookup or unrelated name-collection traversal.
