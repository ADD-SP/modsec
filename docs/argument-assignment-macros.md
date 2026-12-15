# Keyed argument assignment macros

Ordinary `setvar` assignments in request-header rule actions can resolve
`%{ARGS_GET:name}` and `%{ARGS_POST:name}` against the transaction's effective
query and form argument views. Lookup uses the existing source views, compares
names ASCII-case-insensitively, retains value bytes, and selects the last
matching argument in that view. A missing key expands to no bytes; the
assignment itself is still made. Values are resolved when the action executes,
so later phase-1 rules can read the assigned TX value. Each transaction has
independent TX state.

This is a bounded implementation slice, not a claim of full ModSecurity macro
compatibility. Only keyed GET and POST forms in ordinary TX assignments are
supported; collection-wide/count macros, headers, cookies, files, dynamic
operands and other contexts are outside scope. Behavior of duplicate selection,
separator spelling and missing values has not yet been independently compared
against unmodified v3.0.17; do not treat local tests as oracle evidence.
