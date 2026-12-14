# Bootstrap design

The first engine is a synchronous Rust library. `RuleSet` is immutable and reusable; each `Transaction<'a>` borrows request method bytes from its caller, so inputs need not be `'static`, and records an independent phase-1 intervention. Parsing and evaluation are separate public operations. The example and integration test load a rule string once and process GET, POST, GET transactions.

## Parser generator decision

We select LALRPOP: it generates both a lexer and LR(1) parser from declared grammar, fulfilling the requirement to prefer generators rather than hand-writing either component. Logos was considered for lexer generation but would leave the grammar parser handwritten or require an additional parser generator; Pest generates a parser but does not provide a separate lexer generator. LALRPOP provides a single cohesive generated pipeline for this small grammar.

The supported grammar is intentionally narrow: exactly `SecRuleEngine On`, then zero or more single-line rules of the form `SecRule REQUEST_METHOD "@streq METHOD" "id:INTEGER,phase:1,deny,status:INTEGER"`; the directive alone is accepted as an empty ruleset, matching the observed v3.0.17 behavior. Unsupported directives, variables, operators, phases, actions, chains, continuations, quoting/escaping variations and malformed input are rejected rather than silently ignored. Method, rule ID, and status are parsed from source and affect runtime behavior. Syntax and numeric-range errors report a one-based line and column with a typed category; numeric range errors retain the integer parse error as their source.
