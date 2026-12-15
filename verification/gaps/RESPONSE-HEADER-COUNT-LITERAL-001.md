# RESPONSE-HEADER-COUNT-LITERAL-001: numeric predicates on a selected response header

- Category: feature verification / compatibility observation.
- Status: implemented; independent review pending.
- Scope: numeric operators on literal `RESPONSE_HEADERS:X-Fruit-Count` values in phase 3, including an explicitly transformed value and a dynamic TX threshold. This is not a general parity claim and does not cover other header families or semantics.
- Implementation/test SHA: `d92b06be447990f969dc11b45de7bed24eb50b54`.
- Native reference: unmodified libmodsecurity v3.0.17 verified with `pkg-config` and runtime identity. Public C++ API, C++17; local synthetic `GET /fruit HTTP/1.1` with only synthetic `X-Fruit-Count` values. Reproducible source: `verification/gaps/response-header-count-probe.cpp`. Run `g++ -std=c++17 verification/gaps/response-header-count-probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/response-count-probe && /tmp/response-count-probe`. Raw output:
  ```text
  native=ModSecurity v3.0.17 (Linux)
  count-12 load=1 request/response=1 intervention=1 status=451
  count-9 load=1 request/response=1 intervention=0 status=0
  count-missing load=1 request/response=1 intervention=0 status=0
  zero-present load=1 request/response=1 intervention=1 status=453
  zero-missing load=1 request/response=1 intervention=0 status=0
  length-pear load=2 request/response=1 intervention=1 status=419
  length-fig load=2 request/response=1 intervention=0 status=0
  length-empty load=2 request/response=1 intervention=0 status=0
  ```
- Observed native results: phase-3 `@gt 10` denied count `12` (451/id69301); values `9`, `10`, and missing continued. `@streq 12` control denied (452/id69302). `@eq 0`: present `0` denied (453/id69303), missing continued. Dynamic phase-3 `TX.limit=3` with `t:length` denied `pear` (419/id919); `fig`, empty, missing and `0` continued. Literal `t:length @gt 3` likewise matched `pear`, not `fig`. Request-header observations had no intervention.
- Rust regression exercises response-phase evaluation, transformed length before comparison, numeric missing-versus-zero, string control, and transaction isolation. Run `cargo test -p modsec --locked --test request_variable_rules keyed_response_header_numeric_predicate_is_response_phase_only` and `cargo test -p modsec --locked --test response_header_numeric`.
- Limits: bounded synthetic cases only; no live traffic, personal/real headers, instrumentation, or broad parity conclusion. This is direct public-API observation, not a Rust execution claim.
