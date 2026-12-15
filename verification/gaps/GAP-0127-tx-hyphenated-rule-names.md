# GAP-0127: ordinary hyphenated rule-language TX names

- **Category / status:** Rule-language behavior difference; bounded ordinary
  hyphen support implemented in PR #525; review requested-changes in progress.
- **Found at:** `85d7ee1c2eb57d83197827b6a168feef78901bca`.
- **Native evidence:** Participating designer's isolated probe of the
  unmodified ModSecurity v3.0.17 archive (SHA-256
  `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`),
  runtime v3.0.17 and `pkg-config` 3.0.17. Archive source/header comparison
  checked 481 files with zero differences from installed build. Reproduction
  bundle artifact `5846814d-6a4e-457c-900e-a005abbdd0cb`; its exact commands,
  configuration and inputs are included below as test cases and in the
  evidence bundle (`reproduce.sh`, `client.cpp`).
- **Observed native result:** Eight isolated configurations loaded without
  parser errors: dynamic generated assignment to `fruitlabel`, `fruit-label`,
  and mixed-case `Fruit-Label`; literal assignment to `fruitlabel`,
  `fruit-label`, and `Fruit-Label`; and overwrite/readback in both dynamic and
  literal forms. Each used TX selectors in lower and uppercase spelling.
  Matching later rules fired; overwrite changed `apple` to `pear`. Dynamic
  readback emitted `value=apple` (11 bytes), then `value=pear` (10 bytes) for
  overwrite; literal readback likewise returned the final value. The native
  host API was not used to set/get collection keys, so no host API behavior is
  inferred from this evidence.
- **Boundaries:** Probe covered phase 1 and one transaction per configuration,
  no direct host collection get API, arbitrary/invalid-name probes, removal,
  arithmetic, later phases, or cross-transaction persistence. Therefore it
  establishes acceptance of the tested ordinary name spellings only, not a
  general name grammar. Native probe recorded `intervention=0` (no denial),
  with rule log messages and expanded logdata confirming later selectors and
  readback. Test exclusively used synthetic offline data.
- **Repair / regression:** The rule-language TX parser/assignment normalization
  accepts letters, digits, `_`, and single non-leading/non-trailing `-`,
  case-insensitively. The public `TxReference::parse`, lookup, and all direct
  host `apply_setvar*` entry points retain their old stricter grammar; the
  compiled rule executor uses a private rule-scoped assignment path. Leading, trailing, repeated hyphens and
  malformed names continue to error. See `crates/modsec/tests/tx_hyphenated_names.rs`
  and state unit tests.
  Re-run with `cargo test --workspace --locked`.
- **Reconciliation:** Existing negative controls remain but are precisely
  separated: host setters and direct setvar APIs reject `bad-name` and
  `fruit-label`; public `TxReference::parse` rejects `fruit-label`, while the
  compiled rule path accepts ordinary internal hyphens. Rule-language parser rejects `fruit--label`,
  `-fruit-label`, and `fruit-label-`. The earlier `fruit--label!` assertion
  was insufficient because `!` alone invalidated that spelling; malformed
  hyphens are now tested without that confound. An assertion rejecting
  ordinary rule-language `fruit-label` is not compatible with measured native
  behavior.
