# Host-side redirect observations

`Outcome::Redirect { status, rule_id, path }` reports a matched SecLang `redirect` action to the host. It is not a deny, and the engine does not build a response, follow the path, or perform network I/O. Destinations are inert host data: absolute, scheme-relative and relative strings are accepted without resolving or fetching them. Ordinary redirect operands expand supported transaction macros; missing values become empty. The legacy field name `path` also carries absolute destinations. Empty operands remain load errors. The status defaults to 302 and a `status` action supplies the selected status independent of its textual order.

```rust
use modsec::{Engine, Outcome, Request};
let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83010,phase:1,redirect:/fruit/pear,status:307\"\n")?;
let mut tx = rules.transaction(Request::new("GET"));
assert_eq!(tx.process_request_headers()?, Outcome::Redirect {
    status: 307, rule_id: 83010, path: "/fruit/pear".to_owned()
});
# Ok::<(), Box<dyn std::error::Error>>(())
```

The host remains responsible for deciding whether and how to apply the observation.

When an observer is installed, `Observer::on_redirect` receives a `RedirectObservation` containing transaction token, phase, source `rule_id`, selected status, and a path borrowed only for the synchronous callback. This event is emitted only for a matched redirect that is effective in `SecRuleEngine On`; detection-only and off modes do not request an intervention. Existing `on_rule` callbacks are preserved and still report the rule/status correlation.

## Rust reference-regression replay

The Rust adapter's ordered stage records now preserve redirect observations as typed `result=redirect`, numeric `status` and `rule_id`, and `path_utf8_hex`. The path is exact UTF-8 bytes, kept separate from status and identity; the adapter never follows it. This includes admitted ordinary redirect destinations; no URL is fetched. A missing stage is not a `continue`, and a supplied response status is input, not an inferred intervention. These observations improve evidence detail but do not make fixture assertions pass: the batch report continues to mark assertions not evaluated absent a verified mapping. Existing result consumers remain valid for prior result variants; this extension does not claim full regression compatibility.

## Redirect/drop admission follow-up (T2840)

Ordinary `SecRule` and `SecAction` accept `drop` as a deny-like intervention,
not a socket-close request: the host receives `Outcome::Deny`. Status 200 falls
back to 403. The last explicit disruptive action selects deny/drop, pass, allow
or redirect. Redirect selects 301–307, otherwise 302 (including inherited status).
Unsupported macro names remain explicit load errors within this bounded engine.
The host, not this library, owns response construction and destination policy.

Permanent tests are grouped in `message_logging::redirect_host_outcome`:
`cargo test -p modsec --test message_logging redirect_host_outcome --locked`.
Author paired evidence and limits are in `verification/host-redirect-drop/README.md`.
Full native debug/error/audit and disruptive message metadata equivalence are not
claimed. Gap records remain open pending independent review/retest.

## Load-time update redirects

Action updates separately accept nonempty literal destinations (including absolute
URLs), and macros for `REQUEST_METHOD`, `REQUEST_URI`, and named
`REQUEST_HEADERS` values. Destinations remain inert host metadata: no URL is
fetched. Other macro families and literal control bytes reject at load time;
non-UTF-8 expanded destinations return a typed execution error. This bounded
macro set avoids changing expansion timing relative to declared mutable actions.
An explicit declared status is retained even outside ordinary redirect's 301–307
normalization; otherwise a 301–307 phase default is retained, or 302 is used.
This update path remains separate from ordinary redirect/drop admission. Evidence
and message/adapter limitations: `verification/gaps/evidence/T2839/REPORT.md`.
