# SELECTOR-A2-HEADER-CAPTURE-001

- Category: semantic difference; status: open; scope: ordinary header-name regex capture.
- Discovered on production checkpoint a744f37bd3cc292ad818b0c86b8e8436e4daead9
  with the new ordinary composition test before its test-only checkpoint.
- Also reproduced on actual main 1aecb789e298e4276db34a365a5c678b9045542d
  with only the self-contained gap regression and input copied into a fresh worktree.
- Input, full observations, commands and limits:
  `verification/ordinary-selector-a2/README.md`, `header-capture.conf`,
  `header-capture.native.*`, `header-capture.rust.*`, `header-capture.main.*`.
- Native 3.0.17: header-name capture TX.1=Basket; Rust: Orchard. Both retain
  message metadata Basket. This persists in the second nonmatching mixed case,
  so mixed replay cannot account for it. Root cause remains to be investigated.
- Permanent selectable test:
  `multi_match::header_name_capture_retains_last_native_candidate_known_gap`
  in grouped `chained_rules`, explicitly ignored as unresolved, not counted passing.
- No production fix, independent revalidation or closure claimed by #1096.
  Ordinary mixed selector scope remains separate; Driver notified.
