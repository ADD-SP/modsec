# GARDEN-HEADER-CAPTURE-REPLAY-001

- Category: semantic difference; status: author-fixed, OPEN pending independent
  integrated verification.
- Discovered on 690175e649c6e29bf286462353db68391682f857, public #1236 comment
  7821588529; original immutable evidence artifact
  437132b6-7809-4bc8-aaa5-78e66e35ff95 (unavailable to this assignment).
- Independently reproduced on c36e0e3a7d6680c9916d214c05e79e151212fe69:
  REQUEST_HEADERS_NAMES Clover/Dahlia capture accumulation returns native
  `>Clover>Dahlia`, Rust `>Dahlia>Dahlia`, despite equal final metadata/capture.
- Same root: per-hit capture snapshots and adjacent TX effects for ordinary
  standalone positive static request/response headers and NAMES. Related final
  capture gap SELECTOR-A2-HEADER-CAPTURE-001 remains separate: correcting only
  final capture does not correct repeated effects. Existing literal-NAMES order
  and pattern projection fixes in #1236 are preserved, not duplicated as new gaps.
- Dedup: HEADER-CANDIDATE-SETVAR-001, REQUEST-HEADER-CANDIDATE-SETVAR-001 and
  SETVAR-HEADER-DUPLICATE-001 concern candidate effects/order; this record
  specifically preserves capture/readback pairing in that replay. No chain,
  multiMatch, dynamic or mixed-selector closure claimed.
- Pre-#1236 b47212a1793b97bc05815096dd9fbb539b2e69e1 already duplicates the
  first retained capture. Not a newly introduced regression in this measured scope.
- Evidence: `verification/header-capture-replay/README.md`, shared physical
  inputs/configs, native/BEFORE/AFTER raw observations, reproduction commands.
  Fix: commit introducing that directory, task T-2572. Permanent grouped test:
  request_fields::header_capture_replay::per_hit_captures_and_adjacent_readback_follow_selected_header_pairs.
- Independent §5.1 confirmation and exact-head §6.4 inventory remain required;
  author self-tests are not gap closure or Safety evidence.
