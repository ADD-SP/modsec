# T2794-REGEX-COUNT-ADMISSION-001

- Category: missing functionality; status OPEN.
- Observed SHA: `18c88b7a2ca25d455ef21c3a206d0034df72f23b`.
- Still present: `5cf826b22107fda98f9e21ec43ff78c44e3c20e3`.
- Native accepts `SecRule &ARGS "@rx ." ...`; Rust rejects with collection count
  supports numeric and ordinary string operators. This is distinct from the
  bare+appended regex per-success TX.count semantics fixed in the related gap.
- Minimized source and raw results: `verification/appended-args-semantics/minimal/
  count-admission.*`; original 12 family/phase/query/form configurations and
  commands: same evidence directory inputs/, before/, after/, README.md.
- Root cause: count operator admission restriction, reproducible without update.
- Task: T-2794 discovered; explicitly excluded from delivered repair, left open.
- Independent verification and implementation/regression: HELD.

## T-2838 author repair (not independent closure)

- Source/test checkpoint: `67448a131d21fb960dfb8f6996001227701e7f84`, on
  fixed main `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`.
- Ordinary non-global regex now admitted across already supported RequestCount
  selectors. Other operator/selector guards are retained. Existing decimal
  count evaluation now uses the common runtime-regex/capture dispatcher.
- Permanent regression: `request_count::regex_admission`, 496 deterministic
  author paired transactions, including the original unchanged minimized rule,
  adjacent selectors, positive/negative operators, captures, macro/transform
  variants, numeric/string controls and two invalid-regex load comparisons.
- Raw input, native/Rust outputs, commands, environment, limitations and clean
  locked build evidence: `verification/regex-count-admission/README.md`.
- Author paired result: zero scoped differences; independent verification,
  review, merge and Gap closure remain HELD. Status remains OPEN.
- Preexisting separate TX-count capture difference discovered during exploration:
  `T2838-TX-COUNT-CAPTURE-001` (OPEN), explicitly not claimed fixed here.
- Full original appended-selector replay still has 12 rejected count-update
  configurations: the next compiler guard rejects ByMsg count target updates.
  Separate OPEN `T2838-COUNT-TARGET-UPDATE-001` preserves this distinct root
  cause and unchanged original evidence. The standalone admission repair does
  not claim those original appended variants compatible.
