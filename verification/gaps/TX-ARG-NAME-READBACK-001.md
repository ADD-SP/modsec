# TX-ARG-NAME-READBACK-001 — host argument-name readback

- Category: functional capability; status: addressed by T-2175, pending independent §5.1 integrated check.
- Scope: Rust `Transaction::readback` for `ARGS_NAMES`, `ARGS_GET_NAMES`, `ARGS_POST_NAMES`, bare and literal-key forms.
- Discovery/source: assigned task T-2175; initial checkout `c0c5327bcf9bb1c077cb14366ead6a87a6ee5ea2`.
- Prior behavior: engine variables/rules could read argument names, but typed public host readback rejected these families.
- Change: generic projection from effective ordinary argument selectors, preserving source resolution and representing each selected key as borrowed bytes.
- Regression: `crates/modsec/tests/readback/transaction.rs::argument_name_readback_projects_effective_sources_without_parsing_or_losing_duplicates`.
- Native comparison: not performed or claimed; this is a host Rust API addition. Driver owns the independent paired integrated check.
