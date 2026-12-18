# OPEN-SECACTION-MESSAGE-001: ordinary terminal SecAction message

- Category: semantic difference, source framing / action grammar.
- Status: author repair; independent integrated confirmation pending. Not closed.
- Task: T-2773; discovered independently by T-2765 adjacent to #1315.
- Found at: `58df8578be9d04e5203055ee8bf0db462bc88a54`.
- Reproduced baseline: `379b3ee767946ed2289452350cab37f154405961`.
- Author repair: `18d0b651362982f72d5b9021e946a1c35a98d36d`.
- Minimal original: `SecAction "id:276501,msg:plum` (29 bytes; no newline).
- Native: admits one unconditional rule; ordinary message is `plum` at phase 1.
- Baseline Rust: rejects the declaration as unsupported/invalid syntax.
- Related originals: LF/CRLF terminal bytes remain message data, and explicit
  phase/pass/log variants have the same admission difference. Closing the outer
  quote or using an open numeric operand are existing agreement controls.
- Cause: generated SecAction grammar allowed a missing envelope close only for
  numeric metadata; compiler action parsing had no terminal message lowering.
- Repair: generated PEG recognizes a complete action prefix and an ordinary
  terminal message. Loader requires physical EOF, preserves available outer
  quote and physical line endings, and compiles/validates every prefix action.
  Numeric physical-token validation still runs first. No blanket open-action
  acceptance, source-ID switch or label-specific behavior.
- Permanent regression: `rule_origin::open_secaction_message` (four tests),
  plus unchanged numeric framing, message logging and phase1 regression suites.
- Evidence and exact commands: `verification/open-secaction-message/REPORT.md`,
  full input files and before/native/after raw observations. Original independent
  archive `e7f44cd8-9d6b-4af5-acb8-dd61375a51ac` (SHA-256
  `f19bfea584ef01019f36e89682e0b972ca6f84ff94ad893d469789834e19afec`), report
  `bf09adf7-a156-4415-9d01-7813aff4d57d` (copied under `source/`).
- Limits: bounded ordinary labels (no whitespace, macros, escapes, nested
  quotes, colon or comma), terminal document scope only. Not full SecLang
  scanner parity or a claim that #1315 introduced the difference. General
  multiline message ownership, Include/composed-origin parity and broader
  metadata grammar remain held, not claimed tested or compatible here.
