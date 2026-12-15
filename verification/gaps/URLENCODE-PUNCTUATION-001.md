# URLENCODE-PUNCTUATION-001 — urlEncode punctuation bytes

- Category: semantic difference (historical; implementation corrected locally)
- Status: fix present; independent post-merge main verification pending (not closed)
- Discovered at: `1e107b09ae16b8d0067b6071b04f0fc863017900`
- Public evidence: PR #234 issue comment `7718952057`, independent run at fixed main
  `8c8da13be2696f560b1500a1a984494b310dcf10`; archived source, command, and raw
  outputs in artifact `4438491c-2ba4-46ac-9134-c0302bf3d8a7`.
- Root cause: Rust's urlEncode implementation retained `-`, `.`, `_`, while
  ModSecurity v3.0.17 percent-encodes these bytes (lowercase hexadecimal).
- Minimal reproducer rule: `SecRule REQUEST_HEADERS:X-Fruit-Label
  "@streq a%2db%2ec%5fd" "id:234001,phase:1,deny,status:403,t:urlEncode"`.
- Input: `X-Fruit-Label: a-b.c_d` (fruit-label synthetic input). Native loads
  the rule and disrupts with status 403; Rust at the cited SHA continues.
  Control `fruit-miss` continues on both.
- Current source regression coverage: `crates/modsec/src/transformations.rs`
  checks punctuation, empty/alphanumeric/space/raw byte and composition;
  public pipeline coverage is in transformation integration tests. Keep this
  issue open until an independent post-merge main comparison confirms the fix.
- Reproduction: at the original SHA run the archived probe as described in
  PR comment 7718952057; the full command and native/Rust traces are in the
  linked artifact. No CRS transactions or external traffic were involved.
- Scope/limits: focused bytes only; this does not establish full urlEncode
  compatibility. Existing tests also show `*` is preserved and `~` encoded;
  no broader punctuation safe-set claim is made without additional official
  evidence.
