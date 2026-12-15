# Retained ordinary-phase tag bytes

`RuleMessage::tags` remains the public, display-oriented `Vec<String>` and its
ordering and duplicate values are unchanged. Lossless original expansion bytes
for ordinary retained messages in phases 1–5 are available through
`Transaction::message_tag_bytes(index)`. The index is the message occurrence
index (the same ordering as `Transaction::messages()`), not a rule ID.

The returned outer slice preserves tag order and duplicates. `Some(&[])` means
the message has no tags; a present tag that expands to no bytes is an element
containing an empty byte vector. Missing macros likewise expand according to
the engine's normal expansion behavior. `None` means the occurrence is invalid
or is not a supported ordinary retained message (for example, a deny record).
Phase zero does not populate this accessor. The accessor does not reconstruct
values from display strings.

```rust
use modsec::{Engine, Outcome, Request};
let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass,log,msg:'fruit',tag:'pear',tag:'pear'\"\n").unwrap();
let mut tx = rules.transaction(Request::new("GET"));
assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
assert_eq!(tx.message_tag_bytes(0), Some(&[b"pear".to_vec(), b"pear".to_vec()][..]));
```
