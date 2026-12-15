# T1208: persistent assignments at matched chain members

- Category: semantic difference (fixed in the captured Rust revision; independent review pending)
- Scope: ordinary scalar GLOBAL/RESOURCE `setvar` timing on matched members of an ordinary chain, plus TX member-local control. No expiry, security, external storage, credentials, sessions, or live traffic.
- Discovery revision: `42fa43ca44186559b8c7f85796bdf7ab20df085e`; delete mismatch reproduced and fixed in `b5e614e4aa40031df85cab6cb3aa348038f46ced` while extending the permanent matrix.
- Native evidence: unchanged locally installed ModSecurity v3.0.17, public C++ API, artifact `verification/gaps/t1208-native-v3017-fruit-chain.tar.gz`, SHA-256 `e641b7d511bf0ee2a5f915f621ea379938f85d85ad21770a344a7219f64d6128`.
- Rust permanent regressions: `global_chain_assignments_follow_each_matching_member_without_duplicate_dispatch`, `global_delete_on_matched_chain_member_survives_later_link_miss`, `global_setvar_in_chain_is_visible_to_child_only_after_starter_matches`, and `tx_chain_child_assignment_is_visible_after_a_later_link_misses`.
- Rust raw targeted outputs: `T1208-rust-global-test.txt` and `T1208-rust-chain-test.txt`.

## Reproduction and observations

Native reproduction: extract the archive to `/tmp/t1208-native` and run
`bash /tmp/t1208-native/run.sh`. The archive preserves the public-API C++ source,
all final fixture configs, raw observations, assertion script, environment and
scope reports in English and Chinese. The measured setup pre-binds synthetic
GLOBAL/RESOURCE fruit keys with phase-1 `initcol`, uses one in-memory engine and
RulesSet per config, and creates a fresh transaction for each GET URI. The
TX analog is same-transaction only. Native output: 25 configs and 150
transactions; all three public API phase returns were successful. Full case
matrix and limitations are in the archived `REPORT.md`/`REPORT.zh.md`.

Rust reproduction on the matching source revision:

```sh
cargo test -p modsec --test global_keyed_reader --locked
cargo test -p modsec --test chained_rules --locked
```

The paired semantic cases assert starter-to-child visibility, child assignment
after a matched member despite a later link miss, a later independent retained
pass/log marker, no assignment or marker after a starter miss, a fresh
transaction's GLOBAL read, child deletion after a later link miss, and the TX
same-transaction analog. The tests also
retain completed-chain controls from prior permanent coverage. Assertions use
pass/log markers and collection/TX reads, not deny/status behavior.

Native v3.0.17 measured: starter assignment is visible to child; child writes
and delete survive a later chain-link miss; starter miss preserves the seeded
`apple`; successful complete chains expose the expected value exactly once;
fresh transactions on the shared engine read GLOBAL/RESOURCE changes; TX
changes are confined to the transaction. A new engine does not inherit the
in-memory GLOBAL/RESOURCE values. The separate initcol controls show that
failed-chain `initcol` remains deferred and successful-chain binding becomes
visible only after completion. This task does not change that behavior.

## Root cause and fix

The evaluator schedules ordinary collection assignment effects at successful
chain-member evaluation, allowing later members to read them immediately and
preventing delayed terminal replay or duplicate dispatch. The additional delete
control exposed that GLOBAL deletion had only been dispatched by the terminal
action path, so a matched child followed by a later miss retained the old value.
GLOBAL delete is now applied at that matched member and skipped by terminal
replay, avoiding duplicate dispatch. Existing standalone, chain, initcol and
TX deletion behavior remains covered. The native matrix is a participating
designer's measurement, not independent verification; reviewer assessment
remains pending.
