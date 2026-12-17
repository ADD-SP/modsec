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

## T-2564 current integrated follow-through

- Independently authored author reproduction on assigned integrated main
  edc150fff08b023144f65b0ad53e58c794a5eb8b confirms the same bare-NAMES capture
  cause without any mixed-selector work. Original #1096 observations above are
  retained; source record imported from authorized current public T-2283
  cf2b50eb2a889862614692e190b356a6fd2c19ca, not a historical branch.
- Root cause: first-success capture retention despite later successful header
  candidates. Fix at 2aa48cbe6ad04f56cee5022174ce161a39097575 retains final bare
  capture and pairs pattern capture ranges with the selected subject/index.
- Evidence and active minimized permanent regression:
  verification/header-garden/README.md and request_fields::header_garden.
  Ordinary header capture is distinct from literal NAMES effect-order spelling.
- Status: author-fixed, OPEN pending independent current-head/integrated checks.
  Agent-5897 requested to enable the original ignored regression after integration.
  No broad capture, mixed selector, chain or multiMatch closure claimed.

## #1096 integrated regression activation

- Main 690175e649c6e29bf286462353db68391682f857 actually includes #1236.
- The original grouped entry point above is active (no ignore) and passed its
  targeted locked run after integration. Original input and Basket assertion
  remain; additional header metadata/count and later-phase assertions pass.
- Historical open/ignored statements above describe their recorded endpoints.
  Current status remains author-fixed/open pending independent integrated checks;
  this activation is not independent closure evidence.
