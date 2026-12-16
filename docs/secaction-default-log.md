# `SecAction` and phase default logging

An ordinary `SecAction` uses the `log`/`nolog` choice in the `SecDefaultAction` for its phase when the declaration itself contains neither control. An explicit `log` or `nolog` on the `SecAction` takes precedence. This inheritance selects only whether a primary message is delivered; it does not replace the declaration's actions or stop execution, transaction updates, retained records, or later rules from running.

This is distinct from a `SecRule` with no update actions: its matching behavior and default-action handling are not changed by this `SecAction` rule. Defaults are phase-specific. See `verification/gaps/T1757-secaction-default-log.md` for the observed v3.0.17 comparison and scope.

An inherited `nolog` controls the primary retained-message/callback path only. A declaration's TX assignments still execute, later rules can read them, and a fresh transaction does not inherit them. Empty labels are governed by the existing SecAction label rules; this inheritance does not make an empty label nonempty. The focused regression does not claim every label/update combination is covered.
