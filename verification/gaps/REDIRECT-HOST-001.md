# REDIRECT-HOST-001 — literal local redirect host observation

Status: implemented, partial paired evidence; broader mode/config fixture matrix remains.

## Native basis

Author-only native observation archive: `T903-native-fruit-redirect-observations.tar.gz` (artifact `77999c09-4f11-44b0-870f-c84ab2895bb2`, SHA-256 `e41670d054fbf2dcf46d1af2e4fbcb432f03db62974d676b53550cf8b65205b3`). It records v3.0.17 provenance, isolated local fixtures, commands, raw stdout/stderr, and results. No destination was contacted. For `SecRuleEngine On`, matching POST and literal `/fruit/pear`, native returns a disruptive 302 redirect with that URL; the same rule does not intervene on GET. Explicit status values 301–307 were observed in both action orders; 200, 300, 308 and 403 fell back to 302 in tested fixtures. Default-action status 307 was inherited. DetectionOnly/Off, nonmatch, remove-by-ID, ctl mode changes, and fresh GET/POST were separately exercised. Empty/missing operands, empty/invalid status and unknown action failed loading. Native deny control had status 403 and null URL, unlike redirect.

The archive explicitly limits claims to listed fixtures; it is not an independent Rust result. Native message/log phrasing is not used to classify deny versus redirect.

## Rust regression / paired observation

At checkpoint `7dacb11cc199f485fc99ee2ee638c0793ba205cd`, `redirect_observation_identifies_source_rule_and_path` loads a literal `/fruit/pear` rule with status 307 and matches GET. Rust returns typed `Outcome::Redirect { status: 307, rule_id: 8803, path: "/fruit/pear" }`; synchronous `RedirectObservation` carries phase 1, source rule 8803, status 307 and the same path. This is consistent with the native tested `redirect:/fruit/pear,status:307` behavior, though the archive's explicit 307 examples use its named paired-order fixtures, not this Rust-generated input. The API is host-only and uses a borrowed path in the callback.

Follow-up against the archived native observations: the implementation now selects explicit redirect statuses 301–307 and falls back to 302 for tested values 200, 300, 308 and 403; absent explicit status inherits `SecDefaultAction` status (or defaults to 302). Public regressions cover these cases. This is still author-side paired fixture evidence, not an independent comparison.

## Limits

No independent comparison was performed. Rust mode/config gates and all control fixtures are not yet paired against native; ctl mode changes and native parser acceptance boundaries remain follow-up. This record does not claim full v3.0.17 redirect compatibility. Source rule observer and typed redirect observer coexist; redirect does not become `Deny`.
