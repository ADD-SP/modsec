# Selected cookie values in retained logdata

On the pinned local ModSecurity v3.0.17 public API, an ordinary selected
`REQUEST_COOKIES.orchard` macro in retained `logdata` projects the value for a
synthetic `Cookie: orchard=peach` request. This bounded Rust support uses the
existing request-variable resolver and preserves selected bytes. The permanent
Rust regression also checks colon syntax, duplicate names (first selected
value), and missing/empty values. This does not claim broader macro syntax or
cookie-format parsing compatibility. See `verification/gaps/T978-cookie-logdata.md`.
