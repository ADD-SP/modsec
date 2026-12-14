# TX-BASE64-UNPADDED-001: strict Base64 decode of incomplete fruit text

- **Category:** semantic difference
- **Status:** open pending independent mainline recheck
- **Discovered on:** `b795d10759e4ef0fd7ac81c6ea01deaf4f65b713`; public finding PR #145 comment 7710590340
- **Scope:** `t:base64Decode` on an ordinary byte string whose terminal `=` padding is omitted. No claim about other encodings or CRS rules.

## Original and minimized evidence

Original benign public-API input: `REQUEST_METHOD=YXBwbGU` (Base64 text for `apple`, missing its terminal `=`). With `@streq apple` and `t:base64Decode`, Rust denied (rule 9201/status 403), while unmodified native v3.0.17 produced no intervention. Padded `YXBwbGU=` matched both. The original paired source, raw outputs and commands are preserved in PR #145 finding 7710590340.

Minimized rule:

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq apple" "id:9201,phase:1,deny,status:403,t:base64Decode"
```

Distinguishing inputs: `YXBwbGU` (unchanged/no match) and `YXBwbGU=` (decodes to `apple`/deny). Related local regression vectors cover `YXBwb` (one more omitted base64 byte), valid unpadded whole quartet `YWJj`, empty input, padded text, malformed text, and existing byte/order controls.

## Cause, change and validation

The byte decoder emitted complete decoded bytes from an incomplete final quartet even though the native strict Base64 decoder rejects incomplete unpadded input. Keep original input unchanged when no `=` occurs and the length is not divisible by four. Whole quartets, padded input, empty and malformed behavior otherwise retain existing paths. Public engine rule pipeline unchanged.

Regression: `transformations::tests::base64_decode_handles_bytes_padding_order_and_malformed_input` and `base64_decode_preserves_unpadded_input_and_decodes_padded_input` in `crates/modsec/tests/phase1.rs`.

Commands: `cargo test --workspace --locked`; reference provenance and original command/output in PR #145 comment 7710590340, using local `/opt/modsecurity-3.0.17` (pkg-config 3.0.17). This PR's pre-change checkout is based on `1a67f2a2d2a779ac56fdeefd0a865b6fcd5b9aed`; exact fixed head recorded by PR. No CRS execution, randomized comparison, or mainline recheck claimed. Independent post-merge reproduction remains required before closing.
