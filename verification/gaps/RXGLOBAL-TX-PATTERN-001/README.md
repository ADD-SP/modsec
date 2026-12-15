# RXGLOBAL-TX-PATTERN-001

- Category: missing feature (fast iteration)
- Status: fixed locally; independent review and fixed-main comparison pending
- Scope: ordinary literal TX values and small regex patterns supplied through `%{TX...}` to `@rxGlobal`; capture and FFI behavior are out of scope.
- Discovery revision: `0c49a6c3f1b1eaabb3df5899984900416b42ed6c`
- Original expected behavior: use the transaction-expanded operand and retain global matching; literal and ordinary `@rx` behavior remain unchanged.
- Original Rust observation: `tests/rx_global.rs::rx_global_keeps_compiled_operand_when_transaction_macro_is_present` expected `Continue`; evaluator explicitly selected the compiled operand for all global operators. In contrast, `tx_regex_numeric.rs` already exercises dynamic ordinary `@rx` expansion.
- Public v3.0.17 observation: installed local unmodified library (`pkg-config --modversion modsecurity`, 3.0.17) with `REQUEST_METHOD "@rxGlobal %{TX.pattern}"`, `TX.pattern=^GET$` set by phase-1 `SecAction`, denies GET with status 411 and leaves POST non-disruptive. Repeated fresh GET transactions also deny. Native probe source: `/tmp/rxg.cpp`; command: `g++ -std=c++17 /tmp/rxg.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/rxg && /tmp/rxg`.
- Raw output is recorded in `raw/reference.txt`. The probe covers only ordinary literal patterns and GET/POST; it does not test adversarial patterns, large inputs, captures, or FFI.
- Local regression additionally verifies TX action readback and fresh transaction isolation.
