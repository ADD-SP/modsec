# PHASE1-REGEX-STICKY-EXPECTATION-001

- Category: verification fault (backend-dependent internal test expectation).
- Status: author correction implemented; independent confirmation pending.
- Found on: main `fbd2c7def48a16456ada9a9e8ab03be842e29c8d`, after #1281 merge `8f97f17f48b7fef4e458e2c63132c2963494ced9`.
- Scope: phase1 `regex_runtime_errors_are_typed_and_sticky`; no production changes.
- Original expectation: a limit-1 regex on a repeated subject must produce a typed execution error, then PreviousExecutionFailed. Reported integration result: initial error assertion fails after JIT selection. Original input and unchanged parent/merge ancestry are preserved in [evidence](evidence/phase1-regex-sticky/README.md). The original backend-failure fixture was not executed in this bounded investigation.
- Root cause: unconditional interpreter-accounting expectation survived intentional ruleset JIT alignment in #1281. A backend-specific trigger is not a stable test of the public sticky-error contract.
- Author correction: `7af2b84b52dfb22ec0b671f4d1a95907cbdebbaa` replaces that trigger with ordinary malformed expanded regex syntax on small GET/POST inputs, for both @rx and @rxGlobal. Typed error/source, no later action, repeated sticky calls, next-phase sticky state, and transaction-local reinitialization are asserted. Ordinary match/nonmatch/empty/capture/reuse has a separate permanent test.
- Fresh author comparison: ten ordinary cases through Rust and pristine v3.0.17 public APIs agree in the measured outcomes; source, raw outputs, provenance, commands, and precise exclusions are in the evidence directory. This is exclusion evidence for the stale expectation, not a claim to have compared old limit accounting or native runtime-error semantics.
- Related remaining scope: [PCRE-LIMIT-001](PCRE-LIMIT-001.md) retains its backend-error and configuration boundaries. No backend exhaustion tests were run, weakened, or declared native-compatible.
- Independent confirmation: pending, including fixed-main integration confirmation; do not close from author results alone.
