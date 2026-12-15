# Host-side redirect observations

`Outcome::Redirect { status, rule_id, path }` reports a matched SecLang `redirect` action to the host. It is not a deny, and the engine does not build a response, follow the path, or perform network I/O. This scoped API accepts only literal origin-relative paths (for example `/fruit/pear`); absolute and scheme-relative destinations are rejected while loading. The status defaults to 302 and a `status` action supplies the selected status independent of its textual order.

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
