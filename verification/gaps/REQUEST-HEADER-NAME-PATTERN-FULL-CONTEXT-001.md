# REQUEST-HEADER-NAME-PATTERN-FULL-CONTEXT-001

- Category: semantic difference. Status: author-fixed, OPEN pending independent
  current-head and integrated verification. Task T-2598.
- Source: public #1239 comment 7823180252, reported on
  9d7f13e7a97c8e85679524c060ef35e3d9c621ed.
- Reproduced at assigned 6e371ff253010e67ac61b2b23f8cb6279dc41599.
- Scope: ordinary standalone positive REQUEST_HEADERS_NAMES static name pattern,
  singular context, paired TX.1/TX.2, adjacent TX effects and subsequent readback.
- Minimal rules/input and permanent raw BEFORE/reference/AFTER results:
  verification/header-name-final/{final.conf,replay.conf,before-inputs.tsv,
  inputs.tsv,before.native,before.rust,replay.before.rust,final.native,
  final.rust,replay.native,replay.rust}. Commands, provenance and limitations:
  verification/header-name-final/README.md and reproduce.sh.
- Content-Type plus moss_rose:leaf, fern_iris:seed gives native final moss/rose
  but baseline Rust fern/iris. Reversal agrees. A duplicate moss repeats the
  difference. Adjacent writes expose reordered accumulation as well.
- Root: matched-only, family-prefixed dictionary reconstruction loses topology
  contributed by unselected request headers. Correct full dictionary projection
  before filtering, retaining context/capture pairing and repeat occurrences.
- Distinct from SELECTOR-A2-HEADER-CAPTURE-001's first-capture retention and
  GARDEN-HEADER-CAPTURE-REPLAY-001's per-hit capture reuse. Preserve both fixes;
  this record covers the remaining full-input projection defect.
- Permanent selectable regressions in shared request_fields target:
  header_name_final::full_dictionary_projection_preserves_final_pairs_and_replay
  and header_name_final::invalid_capture_operator_is_a_load_error.
- Finite author evidence is not independent closure or §6.4 evidence.
