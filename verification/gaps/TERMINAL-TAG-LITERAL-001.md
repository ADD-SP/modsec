# Terminal ordinary-text tag literal admission

- Status: implemented in this PR; independent review and integrated-main recheck pending.
- Class: load/retained-text compatibility difference. Scope is only a final ordinary-text `tag:'label` with its closing apostrophe absent at the eligible physical terminal boundary. This is not a general relaxation of quoted actions.
- First public report: PR #937, comment 7780515251; public reproduction record identifies integrated endpoint `08b492a0ae3730a224f4b44a91793a8619e6b618` and both preceding endpoints. It records 34 corresponding Rust load rejections. The exact original input is:

```apache
SecRuleEngine On
SecRule REQUEST_METHOD \
 "@streq PATCH" "id:97603,phase:1,pass,log,tag:'basket.note-68!"
```

- Original source and results: the input above is archived verbatim in the public comment, not reconstructed here. The comment reports native v3.0.17 accepts it, retaining rule ID 97603 and tag bytes `6261736b65742e6e6f74652d36382122` (`basket.note-68!"`); PATCH hit, POST miss and fresh PATCH hit were observed. The original Rust result was a load rejection (`invalid action list`). An author-side source-only prototype replay against the assigned pre-change source is retained in artifact `0b21507f-64bd-40e8-8bfa-667760575ea0`; its `baseline-original.log` records that rejection. This PR's permanent regression reruns the original through `Engine.load` and tests static label and transaction reads.
- Implementation: generated PEG `terminal_tag` recognizes a final tag following a complete ordinary action prefix; compiler attempts this narrow parser only after standard action parsing fails, uses existing physical-ending eligibility, and appends the recovered terminal tag after earlier tags. No rule IDs, expected labels, or test names are special-cased. Existing lexer/parser and compile/metadata path are reused.
- Reconstructed regressions (not part of the archived original): direct continuation LF/CRLF, terminal EOF/LF/CRLF; three-level child/middle/root EOF/LF/CRLF combinations; earlier unrelated sibling; repeated closed tags and their order; nearby malformed action/label controls. The regression checks GET-independent pass/log behavior with fresh PATCH/POST/PATCH transactions and metadata/readback. Existing shared integration target `final_unterminated_continued_action` retains the #937 unterminated-message control.
- Before/after self-test: `cargo test -p modsec --test rule_origin --locked` on the assigned pre-change revision had no terminal-tag matrix; the public original's pre-change Rust rejection is recorded above. On this implementation it ran 9 tests, including the 4 new matrix cases, all passed. Exact command: `cargo test -p modsec --test rule_origin --locked`. No fresh paired native run was performed in this turn; native bytes and outcomes are attributed to public #937 comment 7780515251, not presented as new measurement. Full workspace, Clippy and format results remain outstanding in this turn.
- Limits: does not establish equivalence for other action forms, whitespace/escaped/quoted label variations, joined-file suffix behavior, all loader errors, or complete v3.0.17 compatibility. No unsafe or FFI production objects changed; §6.4 affected-object inventory is empty.
