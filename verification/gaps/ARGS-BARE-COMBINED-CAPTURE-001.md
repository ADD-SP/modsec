# ARGS-BARE-COMBINED-CAPTURE-001 — query-only combined final capture

- Category: semantic difference, FAST Phase 1.
- Status: candidate repair; independent integrated confirmation pending, not closed.
- Discovery: public #1258 comment 7825042065 on 0716afcbc3dc5cb1936efbfbb19b07579fb02b2f.
- Reproduced baseline: 42cb23b53892ca5715734881baa3b9bfd7291e75, task T-2628.
- Scope: positive standalone phase-1 bare ARGS regex capture on query inputs.
- Minimal example: no-effects.conf with `/garden?leaf=pear&stem=plum`.
  Native current and subsequent capture: plum; Rust baseline: pear despite current
  singular value plum. Effects case also repeats pear in each TX RHS expansion.
- Root cause: bare combined route omitted from successful per-candidate capture
  retention/replay. Final capture also needs existing grouped-context indices,
  not the physical vector's last entry, for interleaved repeated names.
- Repair: retain paired snapshots and publish the existing grouped winner;
  reuse unchanged candidate-major TX schedule. No order/provenance change.
- Permanent inputs, raw before/native/after outputs, commands, versions and limits:
  verification/bare-combined-capture/; selectable regression module
  crates/modsec/tests/ordinary_macro_setvars/bare_combined_capture.rs.
- Controls: fresh/carry/readback, no hit/empty, reversed/interleaved repeats,
  transformed subjects, no TX actions, adjacent ARGS_GET, host state errors.
- Separate from ARGS-GET-BARE-CAPTURE-001 and three-key order follow-up T-2627.
- No forms, selector/pattern/keyed or argument_substring changes; #1262 assertion
  preserved. No direct unsafe change; indirect operand impact notified to Driver.
