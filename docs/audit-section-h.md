# Audit section H serialization

Explicit H selection is supported by the in-memory JSON, legacy text,
native-text and Native Serial serializers (including configured Concurrent
persistence). A/Z framing and all other section checks are preserved. With zero
messages, Native emits an empty H section; JSON emits producer and an empty messages
array. Unselected H emits neither. Rule audit policy and the actual native-retained
save stream determine membership, not the broader legacy `messages()` view.

Native H contains ordered rule log lines: message, source/line where known, rule
ID, revision, data, severity, version, maturity, accuracy, duplicate-preserving tags,
connection hostname, decoded path without query, transaction ID and available
match reference. JSON uses `transaction.producer` and `transaction.messages`, with
message/details objects and native string-valued metadata. Components preserve
configured order and values. Producer engine identity is honestly
`modsec-rust/<version>` and connector is empty (no connector API), not a fabricated
libmodsecurity identity. Engine mode reflects the effective transaction mode.

Lossless saved msg/tag/logdata bytes are associated with each retained occurrence,
including audit-only records; source attribution is not guessed by rule ID or
zipping the legacy message stream. Native text hex-escapes nonprintable octets;
data/revision/version/tags also escape quote/backslash as native does. Native data,
URI and reference use its 200-byte limit plus omission count. JSON uses standard
string escaping and keeps full data; invalid UTF-8 message/tag values return
`InvalidContext`, as the existing JSON serializer does for other text facts.

Limits: full native operator match wording/reference is available only where the
engine retained the corresponding match explanation. Unavailable explanations
remain empty, not invented; complex chains, custom operators and ambiguous matches
are not claimed byte-compatible. Source-less loading reports unknown source/line
as empty/zero; use source-aware loading to retain provenance. Existing excluded
intervened/failed inspections and unsupported other sections remain unchanged.
JSON configured filesystem writers are still unsupported. See
`verification/audit-storage-residuals/T2795.md` for measured bounds and evidence.
