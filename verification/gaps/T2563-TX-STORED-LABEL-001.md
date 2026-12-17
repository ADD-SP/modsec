# T2563-TX-STORED-LABEL-001 — Ordinary TX stored display label

- Category: semantic difference; status: implemented, independent integrated retest pending.
- Report: public #1154 comment 7820706153; discovery/reproduction baseline
  edc150fff08b023144f65b0ad53e58c794a5eb8b; task T-2563.
- Minimum: verification/tx-label-spelling/minimal.conf. Assign tx.Rose=petal,
  then match whole TX. Native logdata TX:Rose, baseline Rust TX:rose.
- Root cause: assignment normalization discarded first-inserted display spelling.
  Different-case update retains the first spelling natively; literal lookup stays
  insensitive and literal metadata retains query spelling. Native TX pattern
  matching defaults to caseless; preserving labels requires that default too.
- Fix: retain first-created label separately from folded lookup identity in
  ordered TX metadata; update/remove/recreate honor that distinction. Preserve
  bucket ordering and normalized public host readback. Compile TX pattern
  selectors caseless by default without changing operator regexes.
- Permanent regression: label_semantics::tx_label_spelling, three grouped tests,
  20 whole/pattern configurations plus exploratory sequence and host errors.
- Evidence: verification/tx-label-spelling/{README.md,README.zh-CN.md}, original
  discovery output, minimized input, raw reference/baseline/fixed outputs, versions,
  failed intermediate attempt and preliminary rejected-load inputs preserved.
  22 final configs /66 transactions per engine; ordered retained messages agree.
- Related but different roots: T2507-001 traversal order, T2492-001 final retained
  context, TX-WHOLE-READBACK-001 normalized host view, TX-MEMBER-SPELLING-001
  literal reference acceptance. No duplicate issue or overwrite of prior evidence.
- Open: independent integrated confirmation; negated-pattern spelling/order,
  mixed-family composition (#1228), chain/capture/expiry, unusual member syntax,
  rehash beyond initial reserve, persistent collections. No blanket closure.
- Fix SHA: task PR checkpoint; independent conclusion must name exact tested SHA.

## Incremental review evidence

On reviewed head 8670c8cb07727b0972ebf8886a7e310af8e25b2d,
reviews 6400336588/6400337064 requested folded collision and explicit
pattern-case controls. Eight new ordinary garden configurations / 24 fresh
transactions per engine agree through unmodified v3.0.17 public API and Rust
public API; original evidence remains unchanged. See
`verification/tx-label-spelling/review.comparison.txt`, raw outputs and bilingual
report. Both sides fold hashing; native selector default is caseless, and scoped
`(?-i:...)` remains effective. No additional root cause or production semantic
fix identified in this review increment. Grouped permanent regressions added.
Status and open scope unchanged; independent confirmation still required.
