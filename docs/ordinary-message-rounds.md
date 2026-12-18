# Ordinary multiMatch rule messages

A supported, non-disruptive, unchained `multiMatch` rule commits each successful
transformation-round context separately. Its ordinary retained messages and
`Observer::on_log_delivery` events therefore preserve multiplicity, order,
round-local `MATCHED_VAR`/capture values and the TX assignments visible at that
round. Equal-valued physical candidates are not merged; returning to earlier
bytes after an intervening change is another round. Keyed request-header
occurrences run newest first, with transformations running forward per occurrence.

`Transaction::messages()` remains the legacy log-flag view;
`retained_messages()` and delivery observations use the commit-time native
message-saving gate. For example, standalone positive multiMatch request rounds
can already have been delivered before final `nolog,noauditlog` actions run.
Those actions must not delete previously delivered records. This is ordinary
message delivery, not debug text or audit serialization. No log bytes are
manufactured for missing native observables.

Measured scope: local in-memory request-header transactions with changed trim,
lowercase and uppercase rounds, repeated physical headers, captures, no match,
empty/missing values and final log flags. This is not a complete chain,
disruptive-action, audit relevance, debug rendering, persistent collection or
all-target-family parity claim. Action case admission and unchanged-adjacent
header round suppression are separate work (#1358). The open Gap and raw
observations are in `verification/ordinary-message-rounds/REPORT.md`.
