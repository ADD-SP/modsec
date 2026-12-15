# Keyed argument assignment macros

Ordinary `setvar` assignments in rule actions can resolve
`%{ARGS_GET:name}` and `%{ARGS_POST:name}` against the transaction's effective
query and form argument views. Lookup uses the existing source views, compares
names ASCII-case-insensitively, retains value bytes, and selects the last
matching argument in that view. A missing key expands to no bytes; the
assignment itself is still made. Values are resolved when the action executes,
so later rules in the same phase can read the assigned TX value. Query values
are available at phase 1; request-body values are observed after body parsing
(phase 2). Each transaction has
independent TX state.

This is a bounded implementation slice, not a claim of full ModSecurity macro
compatibility. Only keyed GET and POST forms in ordinary TX assignments are
supported; collection-wide/count macros, headers, cookies, files, dynamic
operands and other contexts are outside scope.

### Focused v3.0.17 oracle probe

An isolated probe used the unmodified locally installed public libmodsecurity
3.0.17 C++ API and synthetic `fruit` / `color` values. It loaded ordinary
`setvar:TX.label=%{ARGS_GET:fruit}` and
`setvar:TX.label=%{ARGS_POST:color}` rules, then tested `TX:label` with a later
same-phase `@streq` rule. The GET assignment and predicate ran in phase 1; the
form assignment and predicate ran in phase 2 after body processing. Results:

| Input | Result | What it establishes |
|---|---|---|
| `/x?fruit=plum` | deny, status 418 | `ARGS_GET:fruit` is accepted and resolves |
| `/x?Fruit=plum` | deny, status 418 | lookup name is case-insensitive |
| `/x?fruit=pear&fruit=plum` | deny, status 418 | last duplicate wins |
| `/x?fruit=plum&fruit=pear` | no intervention | last duplicate still wins |
| `/x` | no intervention | missing key assigns no matching value |
| POST `/x`, body `color=blue` | deny, status 419 after body processing | `ARGS_POST:color` resolves in phase 2 and later same-phase predicate sees the assignment |

Harness: `/tmp/assign_oracle.cpp`; compiled and run with
`g++ -std=c++17 /tmp/assign_oracle.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/assign_oracle`
and `pkg-config --modversion modsecurity` reported `3.0.17`. The harness uses
the public `ModSecurity`, `RulesSet` and `Transaction` APIs; each input uses a
fresh transaction, `processURI`, `processRequestHeaders`, and for POST,
`appendRequestBody`/`processRequestBody`, followed by the public intervention
API. These cases establish observed oracle semantics, not broad compatibility
or byte-for-byte TX inspection. The local Rust regressions separately assert
the assigned bytes, missing-value assignment, case folding, non-UTF-8 value,
duplicate selection, subsequent predicates and transaction reset. Oracle
parity for empty/malformed components and host overrides remains untested.
