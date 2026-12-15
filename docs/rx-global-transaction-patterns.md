# Dynamic transaction patterns with `@rxGlobal`

A `%{...}` operand is expanded for each transaction before `@rxGlobal` is dispatched. For example, `SecAction "id:1,phase:1,pass,nolog,setvar:TX.pattern=^GET$"` followed by `SecRule REQUEST_METHOD "@rxGlobal %{TX.pattern}" "id:2,phase:1,deny,status:403"` denies GET and leaves POST unchanged. `@rxGlobal` still uses the global matcher; this does not substitute ordinary `@rx` semantics. Literal operands are unchanged, the rule remains immutable, and the expanded value is transaction-local.

The public v3.0.17 check used the ordinary `^GET$` pattern against GET, POST, then GET in separate transactions; results were deny/411, pass/200, deny/411. Reproduce from the recorded probe in `verification/gaps/RXGLOBAL-TX-PATTERN-001/README.md`. The Rust public-API regression covers matching and nonmatching ordinary TX labels, readback, and fresh transactions. No capture or FFI changes are included.
