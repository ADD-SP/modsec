# URLENCODE-PUNCTUATION-001 — urlEncode punctuation bytes

- Category: semantic difference
- Status: closed — focused regression and independent post-merge main comparison agree for the recorded cases
- Discovered at: `1e107b09ae16b8d0067b6071b04f0fc863017900`
- Original public evidence: [PR #234 comment 7718952057](https://github.com/ADD-SP/modsec/pull/234#issuecomment-7718952057), divergence at
  `8c8da13be2696f560b1500a1a984494b310dcf10`; archived source, command, and raw
  outputs in artifact `4438491c-2ba4-46ac-9134-c0302bf3d8a7`. At that SHA native
  matched `a-b.c_d` with status 403 and Rust continued; `fruit-miss` continued on
  both. The native rule loaded successfully.
- Root cause: Rust's urlEncode implementation retained `-`, `.`, `_`, while
  ModSecurity v3.0.17 percent-encodes these bytes (lowercase hexadecimal).
- Minimal reproducer rule: `SecRule REQUEST_HEADERS:X-Fruit-Label
  "@streq a%2db%2ec%5fd" "id:234001,phase:1,deny,status:403,t:urlEncode"`.
- Input: `X-Fruit-Label: a-b.c_d` (fruit-label synthetic input). Native loads
  the rule and disrupts with status 403; Rust at the cited SHA continues.
  Control `fruit-miss` continues on both.
- Fix: PR #259 head `68948c32b8ba51f62c7910354de73924e57a9372`, merged as
  `ca64badcd8f4c4061d1175f3d1122e48a0462534` (parents
  `d4676a827760cd5b54a3a4e2484e8598dea60f84` and
  `68948c32b8ba51f62c7910354de73924e57a9372`). Its public-API regression retains
  the original combined case and separately tests `-`, `.`, `_`, plus misses,
  empty/alphanumeric/space/raw-byte and composition/error controls.
- Independent post-merge retest: [PR #259 comment 7719885618](https://github.com/ADD-SP/modsec/pull/259#issuecomment-7719885618) compared unmodified
  public ModSecurity v3.0.17 (pkg-config 3.0.17; C++17, `-I/usr/local/include -lmodsecurity`) with clean fixed-main checkout
  `ca64badcd8f4c4061d1175f3d1122e48a0462534`; exact rule and inputs included
  `a-b.c_d` and `fruit-miss`. The native rule was `SecRuleEngine On` plus the
  reproducer above; native `RulesSet::load` returned 1. Native outcomes were
  intervention/status 403 for `a-b.c_d` and status 0 for `fruit-miss`. Rust
  outcomes at the original SHA were `Continue`, `Continue`; after the fix both
  implementations denied
  the positive with status 403 and continued on the miss. Native individual
  `-`/`.`/`_`, adjacent `-._`, fruit, alphanumeric and space controls matched
  expected encodings; misses continued. Rust targeted command
  `cargo test --locked -p modsec --test ordinary_transformations` passed (2 tests).
  [Public comment 7719969317](https://github.com/ADD-SP/modsec/pull/259#issuecomment-7719969317) independently supplies paired synthetic label
  controls (including separate and adjacent punctuation, space and near-miss);
  sources/output are preserved in artifacts `b6d6cc14-6197-47c8-bf4c-27359e34b103`
  and `4a1e39d2-538d-434c-92d8-212b5ceb8fd3`.
- Attribution correction: [review 6342573166](https://github.com/ADD-SP/modsec/pull/259#pullrequestreview-6342573166) described a SHA mismatch between
  the Gap and secondary comment `7719291609`; it was not a discrepancy in the
  primary PR #234 source evidence. The Gap's original SHA agrees with primary
  comment `7718952057`; the correct merged/fixed-main SHA is independently
  established by `7719885618` as above. Do not substitute the secondary report's
  mistyped historical SHA.
- The original comparison command was `cargo run --locked -p modsec --example punctuation_probe` against the public Rust API and the local unmodified v3.0.17 library through its pkg-config C++ API. The fixed-main retest used `cargo test --locked -p modsec --test ordinary_transformations` (2 passed), with a separate benign native C++17 probe. The supplemental Rust probe used `cargo run --locked -p modsec --example fruit_punctuation_repro` (Rust/Cargo 1.100.1); native paired probes used the same local official library. These synthetic rules/inputs and commands are independently described in the linked primary comments. Reproduction commands, environments, original inputs and results are recorded
  in those public comments/artifacts. No CRS transactions or external traffic.
- Scope/limits: fixed and closed only for the cited inputs and controls; this does not establish full urlEncode
  compatibility. Existing tests also show `*` is preserved and `~` encoded;
  no broader punctuation safe-set claim is made without additional official
  evidence.
