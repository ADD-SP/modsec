# GEO patterns and counts

With a local MaxMind database configured by `SecGeoLookupDb`, successful
`@geoLookup` populates transaction-private GEO fields. No resolver is used.
`GEO:/city/` selects member names case-insensitively; PCRE inline modifiers can
override this. Patterns containing a pipe must be single-quoted, for example
`GEO:'/^(CITY|POSTAL_CODE)$/'`. Unquoted pipe patterns and count exclusions
(`!&GEO`, `&!GEO`) are rejected, as in the measured native profile.

`&GEO`, `&GEO:CITY` and `&GEO:/country/` produce one decimal count candidate,
including zero when no fields match. Counts can be combined with ordinary GEO
selectors. Normal transformations and operators process those count bytes.
Matching ordinary fields expose canonical `MATCHED_VAR_NAME` (e.g. `GEO:CITY`);
counts expose `GEO`, `GEO:CITY` or `GEO:regex(country)` respectively.

Exclusions follow native selector identity rather than a universal subtraction:
an identical, case-sensitive selector is removed, while whole/pattern selectors
also filter named exclusions. Literal member selectors ignore nonidentical
exclusions. Count wrappers ignore member-key exclusions: `&GEO|!GEO:CITY` counts
all fields, whereas `&GEO|!GEO` removes that count selector. Successful candidate
TX assignments run once per candidate in the selected dictionary order.

A lookup miss preserves earlier fields in the same transaction, including
across phases. A fresh transaction starts empty. Multiple successful lookups,
legacy databases, reload behavior, malformed name patterns, and complete
logging parity are not covered by this slice. See
[`verification/geo-pattern-count/README.md`](../verification/geo-pattern-count/README.md)
for exact evidence and limitations; `GEO-LOOKUP-PROFILE-001` remains open.
