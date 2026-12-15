# T-1303 later-phase retained tag bytes

This increment stores the already-expanded tag octets for ordinary retained
messages in positive phases (including request-body and response-header phase
messages), alongside the existing display projection. It does not alter phase
zero, message order, tag order, duplicate expansion, borrowing, or transaction
ownership. A message with no tags is `Some(&[])`; an empty expanded tag remains
one empty element; an unavailable occurrence is `None`.

## Reproduction and evidence

The original phase-one paired fixture and its v3.0.17 source/build/runtime
provenance remain in `T-1265-native/` (`rules.conf`, `inputs.tsv`, `client.cpp`,
`commands.txt`, `raw.stdout`, `REPORT.md`). Its measured boundary explicitly
excluded later phases. The phase-three public v3.0.17 message observations for
synthetic response-header values are recorded in `T1176-retained-response-metadata.md`
and raw source/output under `T1176-native/`; the same physical `tag.conf` is
used by the Rust test. Those observations establish message/tag display
expansion, but not raw non-UTF-8 bytes for later phases. This Rust increment
adds byte-access assertions and is author self-test, not independent native
byte parity evidence.

Run the focused regression with:

```sh
cargo test -p modsec --test rule_messages later_phase_tag_bytes_are_retained_per_message_and_transaction --locked
```

It covers phase 2 and phase 3 positive messages, repeated/empty tags, absent
macro expansion, fresh transactions, and cross-transaction isolation. A
separate existing phase-one paired fixture continues to cover encoded input.
No phase-zero behavior, new sink, observer redesign, security case, or traffic
is involved. Error handling remains the existing fallible expansion path.
