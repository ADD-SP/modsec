# Native audit part serialization

`Transaction::serialize_audit_serial` supports canonical A/B/C/D/E/F/G/H/I/J/K/Z
ordering. A and Z are mandatory. Selected D/G/I/J/K are **empty framed sections**,
matching the unmodified v3.0.17 public Native serializer, not implementations of
those parts' documented future contents. C/E remain omitted for absent or empty
bodies. H uses retained audit message occurrences, including audit-only messages.

See `cargo run -p modsec --example audit_parts_garden --locked --offline` for an
in-memory example. `SecAuditLogParts ABIJDEFHZ` now serializes on ordinary supported
transactions with complete connection, request and response facts. Configured
Native Concurrent persistence uses this serializer; selected placeholders survive
file readback and index byte lengths include their framing. Rule loading alone
never authorizes filesystem access; explicit private-tree authorization is unchanged.

Legacy text and JSON adapters retain their existing narrower admission contracts.
Configured Serial/JSON writers, intervened/failed transactions, repeated native
logging side effects, incomplete host metadata, and complete message explanation
parity remain outside this increment. Missing facts and invalid serialization
context still return typed errors. No clock or identity is guessed by the explicit
in-memory serializer. This is not whole-engine compatibility or Gap closure.

Reproduction and exact raw observations: `verification/audit-parts/REPORT.md`.
