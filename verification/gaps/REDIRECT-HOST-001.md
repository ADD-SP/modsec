# REDIRECT-HOST-001 — literal local redirect host observation

Status: implemented, scoped paired observations for core outcome and mode gates; parser/config-control matrix remains partial.

## Native basis

Author-only native observation archive: `T903-native-fruit-redirect-observations.tar.gz` (artifact `77999c09-4f11-44b0-870f-c84ab2895bb2`, SHA-256 `e41670d054fbf2dcf46d1af2e4fbcb432f03db62974d676b53550cf8b65205b3`). It records v3.0.17 provenance, isolated local fixtures, commands, raw stdout/stderr, and results. No destination was contacted. For `SecRuleEngine On`, matching POST and literal `/fruit/pear`, native returns a disruptive 302 redirect with that URL; the same rule does not intervene on GET. Explicit status values 301–307 were observed in both action orders; 200, 300, 308 and 403 fell back to 302 in tested fixtures. Default-action status 307 was inherited. DetectionOnly/Off, nonmatch, remove-by-ID, ctl mode changes, and fresh GET/POST were separately exercised. Empty/missing operands, empty/invalid status and unknown action failed loading. Native deny control had status 403 and null URL, unlike redirect.

The archive explicitly limits claims to listed fixtures; it is not an independent Rust result. Native message/log phrasing is not used to classify deny versus redirect.

## Rust regression / paired observation

At checkpoint `7dacb11cc199f485fc99ee2ee638c0793ba205cd`, `redirect_observation_identifies_source_rule_and_path` loads a literal `/fruit/pear` rule with status 307 and matches GET. Rust returns typed `Outcome::Redirect { status: 307, rule_id: 8803, path: "/fruit/pear" }`; synchronous `RedirectObservation` carries phase 1, source rule 8803, status 307 and the same path. This is consistent with the native tested `redirect:/fruit/pear,status:307` behavior, though the archive's explicit 307 examples use its named paired-order fixtures, not this Rust-generated input. The API is host-only and uses a borrowed path in the callback.

Follow-up against the archived native observations: the implementation now selects explicit redirect statuses 301–307 and falls back to 302 for tested values 200, 300, 308 and 403; absent explicit status inherits `SecDefaultAction` status (or defaults to 302). Public regressions cover these cases. This is still author-side paired fixture evidence, not an independent comparison.

## Reproducible paired cases (literal fruit paths only)

The author-only native archive above contains exact config fixtures, native client, commands and raw outputs; Rust counterparts are the public integration tests in `crates/modsec/tests/redirect_host_outcome.rs`. Re-run the Rust half with `cargo test -p modsec --test redirect_host_outcome --locked`; native reproduction commands are in the archive README. Both sides use only `/fruit/...` literals and synthetic local requests; neither contacts or follows a destination.

| Case | Native archived observation | Rust public regression |
|---|---|---|
| On, matching GET, `/fruit/pear`, explicit 307 before/after redirect | accepted; URL `/fruit/pear`, status 307 | `redirect_is_a_host_observation_and_status_order_is_irrelevant`: typed Redirect/status 307/path/rule ID |
| On, default `/fruit/apple`, GET hit then POST miss in fresh transaction | GET redirect status 302; fresh nonmatch no intervention | `redirect_defaults_to_302_and_does_not_leak_between_transactions`: Redirect then Continue |
| Explicit status selected/fallback; default action status inheritance | 301–307 selected; tested 200/300/308/403 fall back to 302; inherited 307 | `redirect_status_selection_matches_v3_fallback_and_default_inheritance` |
| Engine mode On / DetectionOnly / Off, matching GET | On intervenes; DetectionOnly and Off suppress intervention | `redirect_mode_gates_match_native_controls`: Redirect / Continue / Continue |
| Invalid absolute, scheme-relative and relative-path operands | archive records invalid/empty controls rejected; does not assert every Rust-rejected spelling | `redirect_rejects_absolute_and_scheme_relative_destinations` (Rust boundary only) |

The native matrix also records remove-by-ID, ctl mode changes, GET/POST/GET/POST reuse, parser errors, source-rule messages, and deny control. Those cases are not all implemented or paired by this bounded Rust API. In particular, per-transaction `ctl:ruleEngine` mode changes remain unsupported here: this bounded compiler rejects unrecognized `ctl` directives rather than silently accepting them, and the transaction evaluator has no per-transaction engine-mode override. The archived native `ctl-detection`/`ctl-off` cases therefore have no valid Rust transaction counterpart; testing rejection would document parser rejection, not establish the requested mode gate. Exact native parser acceptance boundaries likewise remain unsupported/unpaired. These exclusions are explicit scope limits, not a claim that the matrix is complete. Native evidence is author-side, not independent verification. Source rule observer and typed redirect observer coexist; redirect does not become `Deny`.

## Repository-resident evidence update

For reproducibility without private artifact access, the relevant plain-text native source, environment, fixtures, raw observations and tabular summary are now checked in under `verification/evidence/redirect-host-v3.0.17/`; the supplied executable was intentionally excluded. That directory's README gives exact native build/run commands and the Rust test command. Native data originated with participating designer agent-2134 and is not an independent result. The paired table above remains a bounded case map; unsupported/unpaired parser boundaries and transaction ctl behavior remain open. No §5.5 closure is claimed.


## T2840 follow-up (supersedes earlier admission limits)

At `6883a88f9a5b0fba862138f4fbfba0f03ce30aa8`, ordinary and SecAction
redirects admit general inert destinations and expand supported macros. Drop is
admitted as deny-like host metadata. Absolute/scheme-relative operands are no
longer rejected for URL shape. The old rejection test is replaced by admission
and invalid empty-operand controls in the grouped `message_logging` target.
Reproduce with `cargo test -p modsec --test message_logging redirect_host_outcome --locked`.
See `verification/host-redirect-drop/README.md` for paired commands and limitations.
The historical observations above remain evidence for their original scope, not
current completeness claims. No self-closure: independent retest and full logging
compatibility remain outstanding.
