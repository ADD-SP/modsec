# Ordinary IP counts

Ordinary rules accept a single literal `&IP:member` target (also `&ip.member`).
It evaluates to decimal `1` when the currently bound IP namespace contains a
value, including an empty value, and `0` when absent or expired. Member lookup
is case-insensitive. `initcol` binding changes take effect after its rule's
other actions, so bind and write in separate rules when needed.

Bare `&IP` follows v3.0.17's empty-member lookup; it is **not** the number of
all members in the bucket. Single quotes inside a literal selector remain part
of its key. Decimal counts use ordinary count transformations and numeric,
string, non-global regex, custom, and unconditional operators, with chain and
capture handling shared with existing counts.

Regex-keyed IP counts, count unions/exclusions, multiMatch, other operator
families, and dynamic member expressions are outside this repair. Unsupported
forms fail explicitly rather than being silently counted as zero. See
`verification/gaps/IP-COUNT-001.json` and `verification/ip-count/README.md` for
actual paired evidence and remaining differences. This is not full IP or
persistent-collection compatibility.

IP count `@geoLookup` subjects are decimal `0`/`1` and ordinarily miss. A miss
preserves prior GEO fields. Permanent tests cover this combined caller with
configured/unconfigured databases and parallel transactions; this is not a
claim of complete GeoLookup compatibility or independent safety clearance.
