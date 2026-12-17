# Practical guide: retained messages, collections, and observers

This guide describes ordinary Rust API projections, not native parity beyond the separately documented measurements. Use caller-owned byte slices and a fresh `Transaction` per request. A matched ordinary rule's expanded `msg` is retained in `Transaction::messages()`; `message_text_bytes(index)` exposes supported original octets while `RuleMessage::message` is a lossy UTF-8 display projection. `logdata` is retained separately. `nolog` suppresses message retention; an unmatched rule produces no record. See [retained message bytes](retained-message-bytes.md) and [attribution](retained-message-attribution.md).

Collection assignments affect the transaction's current collection binding and are visible to later evaluation according to collection scope. TX state is transaction-local; GLOBAL/RESOURCE state uses its explicit engine binding and may be visible across transactions. `initcol` binding takes effect at its action point, so later actions and rules observe ordered effects. Do not infer persistence from TX examples. For key selection, presence, empty values, expiry and assignment limits, see [scoped expiry](expirevar-scoped-collections.md), [unbound resource assignments](resource-unbound-assignment.md), and the `GLOBAL_COLLECTIONS.md` / `RESOURCE_COLLECTIONS.md` crate references.

`SecDefaultAction` supplies inheritable actions to eligible ordinary rules; explicit rule actions take precedence. Default `setvar` expressions are evaluated at runtime against current transaction state, not frozen while loading. Defaults remain phase- and match-sensitive; an unmatched ordinary rule does not execute inherited assignments. See [runtime TX defaults](default-action-runtime-tx.md) and [phase message projection](phase-default-message-position.md).

A registered `Observer` runs synchronously and should be thread-safe (`Send + Sync`); callbacks borrow event data only for the callback. Ordinary rule/message/assignment notifications report engine events, not host logging I/O or an audit log. Phase diagnostics report bounded typed outcomes and never include request bytes or error text. Avoid storing borrowed slices unless copied. See the detailed [observer guide](observer.md).

## Focused local regression commands

Run a test by its fully qualified Rust name with `-- --exact`; these selectors were checked against the current test binaries:

```sh
cargo test --locked -p modsec --test collection_state global_regressions::global_keyed_reader::global_dotted_and_colon_readers_share_engine_collection_across_transactions -- --exact
cargo test --locked -p modsec --test default_action_groups default_action_setvar::runtime_default_macros_use_current_transaction_state_for_rules_and_actions -- --exact
cargo test --locked -p modsec --test message_logging rule_messages::late_phase_default_message_projects_to_rules_and_secactions -- --exact
cargo test --locked -p modsec --test phase_diagnostics debug_log_level::level_four_records_phase_two_ordinary_evaluation_only -- --exact
cargo test --locked -p modsec --test extension_regressions phase_call_observer::phase_four_reprocessing_is_opt_in_and_reuses_borrowed_body -- --exact
```

These are synthetic local Rust regressions; they do not invoke native ModSecurity, a policy corpus, network traffic, or an audit/log sink. `-- --list` can enumerate each shared test binary. Test source modules now live under `crates/modsec/tests/{message_logging,collection_state,...}/`; historical reports retain their original commands and paths as recorded at the time.
