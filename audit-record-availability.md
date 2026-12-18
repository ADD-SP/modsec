# Native Serial records after header intervention

A finalized selected Native Serial audit record is available after a phase-one
intervention. This also applies to opt-in configured Serial/Concurrent writers.
An intervention is not an execution failure. Selection and runtime audit controls
are unchanged; serialization does not run or resume any rules.

Supply connection facts and every selected section's host facts. Missing facts
still produce typed serialization errors, not invented bytes or successful empty
records. F uses the request protocol, as Native v3.0.17 does, independently of the
response protocol. For Native B/F serialization provide complete protocol bytes
(e.g. `HTTP/1.1`); the REG host adapter converts the upstream version token using
native's `HTTP/` prefix, including the supplied empty token. Absent remains absent.

The legacy text and JSON serializers keep their earlier intervention eligibility
limits. Existing H rendering remains bounded: missing match explanation/provenance
is not repaired here. A passing original audit predicate is not full-record or
full §5.3 compatibility. See `verification/audit-record-availability/REPORT.md`.
