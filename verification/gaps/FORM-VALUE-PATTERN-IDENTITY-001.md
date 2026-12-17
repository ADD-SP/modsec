# FORM-VALUE-PATTERN-IDENTITY-001

- Category: semantic discrepancy. Status: fix implemented; OPEN pending independent
  integrated confirmation. Task T-2597. Discovery PR #1247 comment 7823170581 at
  integrated d2d5e8b7f6d48d39554e160c28b7046f833666dc; reproduced at
  6e371ff253010e67ac61b2b23f8cb6279dc41599.
- Scope: ordinary positive standalone ARGS_POST slash-pattern MATCHED_VAR_NAME,
  copied into TX and read via public transaction API.
- Minimal input/config: `verification/form-value-pattern/name.conf`, ordinary
  `plum=peach` (also repeated/interleaved controls). Native `ARGS_POST:plum`;
  baseline Rust `ARGS_POST:/^plum$/`. Loads/stages succeed, no intervention.
- Root: candidate identity fell through to selector spelling instead of using the
  resolved member key. This has no dependency on capture or RULE metadata.
- Repair: use family plus resolved physical key for this bounded ordinary route;
  preserve literal and name-family behavior. Pattern replay's singular context
  uses the measured final member group; do not reverse like literal keyed forms.
- Evidence and commands: `verification/form-value-pattern/README.md`, name.conf,
  before/name.{native,rust}, after/name.rust, native.cpp/client.rs/reproduce.sh.
- Separate root and regression from FORM-VALUE-PATTERN-CAPTURE-001. Existing
  ARGS-MATCHED-NAME-001 concerns other argument identity routes; this record keeps
  the concrete ordinary POST pattern counterexample, scope and receipts explicit.
- Permanent regressions: request_fields::form_value_pattern. Capture-independent
  name reduction, literal and singleton controls, multiple selected names,
  renamed fruit fields, empty/nonmatching/fresh transactions.
- Fix checkpoint: 38a5ba15b8cb7db6364dadffc74fbcd1bad88c16.
- Remains open until independent integrated confirmation; no historical execution
  or introduction-time attribution.
