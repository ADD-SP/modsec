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
  compiled rule executor uses a private rule-scoped assignment path. Leading and trailing hyphens and
  malformed characters continue to error. See `crates/modsec/tests/tx_hyphenated_names.rs`
  and state unit tests.
  Re-run with `cargo test --workspace --locked`.
- **Reconciliation:** Existing negative controls remain but are precisely
  separated: host setters and direct setvar APIs reject `bad-name` and
  `fruit-label`; public `TxReference::parse` rejects `fruit-label`, while the
  compiled rule path accepts internal hyphens. Rule-language accepts `fruit--label` as well as ordinary single internal
  hyphens, based on the NEW reconstructed public client configurations in the
  native evidence artifact. These are reconstructed measurements, not recovery
  of the unavailable original malformed run/input for public comments
  7741617550 and 7741786109; the historical reported source is unknown. Native
  measurements found literal/generated assignment, update, case-insensitive
  query and readback operational for `apple--pear`, `bad--label`, and other
  plain labels. Rust regression `repeated_internal_hyphens_work_in_literal_assignment_update_and_selector` covers the measured bad--label shape. Leading/trailing hyphens remain rejected. Public host setters, direct setvar APIs, and public `TxReference::parse` remain stricter; only compiled rules use this grammar.

- **Additional native evidence:** Agent report identifies reconstructed evidence artifact `17fa00cd-9a45-4a64-96c6-9a163029d8a3` (archive SHA-256 `14d67af5f7617a8f4b8f52898305c483e5e00284720b4e046805a1084fa97f85`), containing 26 configurations and raw outputs. Inputs are explicitly reconstructed because the original malformed-run artifact was unavailable. Results: literal and generated assignment operated for `apple--pear`, `bad--label`, `apple---pear`, signs at boundaries and other labels; loads succeeded and updates/query/readback worked. See archive README for limitations and exact reproduction.
