# Candidate observer

This narrow observer executes only locally supplied v1 JSON records with one trusted, fixed SecLang source. It is not a comparator, CRS runner, or readiness certificate. Inputs whose rule source differs, whose envelope is unsupported, or whose types/byte values are invalid fail closed. Engine load errors are reported as `rejected`; envelope and unsupported cases are `unsupported`. The transaction output derives `stage_id` as `<scenario id>#<index>:derived`; it is not a manifest identity match. Engine stages and public server logs are returned. Audit messages are pending because the current slice does not render audit output. Status reflects supplied host response status. State is isolated per scenario; transactions share one compiled engine but use independent transaction states.

Build against the supplied engine source tree (must have Cargo.lock):

```sh
verification/crs/candidate-observer/build.sh /path/to/engine /tmp/candidate-observer
/tmp/candidate-observer /path/to/engine /path/to/trusted-rules.conf < synthetic.jsonl
```

The build runs `cargo build --locked` for both source trees and uses `rustc --extern modsec` from the source-built engine. Rule files must be trusted, ordinary inert local rules without includes. This implementation supports simple requests and request/response header/body/logging lifecycle only. It does not establish engine/adapter equivalence, FTW stage identity, audit parity, or support for arbitrary rules. No corpus is run.
