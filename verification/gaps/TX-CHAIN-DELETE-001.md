# TX-CHAIN-DELETE-001: ordinary TX deletion timing in chains

- Category: semantic difference
- Status: fixed; Rust regression added (independent fixed-main comparison remains applicable)
- Scope: ordinary scalar `setvar:!TX.name` on a matching chain member
- Native evidence: artifact `9d4f85aa-10d3-4bc4-893f-1c83051479ca` (`T807-native-public-unset-order-evidence.tar.gz`, SHA-256 `e97e504e4b507130e7f503d554bd45292586f3994e8859a54797df1c868dbaf7`)
- Reference: unmodified ModSecurity v3.0.17, public API, synthetic local transactions; reproduction instructions and native environment are in the artifact README.

## Observation and reproduction

The native matrix covers absent, empty, and populated TX values; delete and assignment action ordering; deletion on starter, middle, and terminal members; next-member observation; and independent readers after a later chain miss. It records ordered public rule messages. Native behavior: deletion is effective as the matching member's action, so the next member sees it; it remains effective when a later chain member misses. An assignment after deletion wins, and deletion after assignment wins. The separate cross-member trials establish that a later member's assignment is not erased by delayed deletion replay.

The initial Rust scheduling had an early path for ordinary TX assignments only; ordinary deletion was left to the regular rule action path, which cannot provide the native next-member visibility for a chain member. This was confirmed with a public Rust API regression, seeded with `TX.fruit=pear`: a matching middle member deletes it, the following member misses, and a later independent rule executes; the host reads `None` after phase completion.

## Fix and verification

Recognize the ordinary `!TX.` spelling in the existing member-local setvar scheduling path. This leaves GLOBAL, IP, regex-candidate, custom-action, flags, and non-TX action scheduling untouched. Regression: `ordinary_tx_delete_runs_on_matching_chain_member_even_if_chain_later_misses` in `crates/modsec/tests/chained_rules.rs`.

Reproduce Rust test: `cargo test --workspace --locked ordinary_tx_delete_runs_on_matching_chain_member_even_if_chain_later_misses`.

Native source matrix and raw outputs are retained in the referenced immutable evidence artifact; this entry deliberately does not claim a full Rust-vs-native replay of every matrix row.
