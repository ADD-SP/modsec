# T-3002 independent current-main multiMatch rerun

Checked current main `00b7c8e8157936cb7abd0bc8e87f732201116268` against unchanged
local fixtures using public native v3.0.17 and Rust APIs. This is verification
only; no production implementation changes or independent gap-closure claim.

- `REG-HEADER-MULTIMATCH-ROUNDS-001`: native minimized-input probe returned
  412/411/411/410 for `Pear`, `PEAR`, `P e a r`, `Plum`, demonstrating two
  changed rounds only for Pear. Rust's permanent `multimatch_spelling` regressions
  pass. Root cause and fix scope are recorded in the gap JSON.
- `ORDINARY-MULTIMATCH-MESSAGES-001`: `verification/ordinary-message-rounds/run.sh`
  compared identical benign fixture/configuration against `/usr/local`
  v3.0.17 and Rust. Both report six callbacks for the changed case with each
  round's TX state; captures, no-match, and other fixtures were also rerun.
  Permanent successful-round regressions pass.
- Cross-check `T2906-ARGS-UNCHANGED-MM-001`: two `value_transformation_rounds`
  tests pass on this SHA. This does not close that separate record.

Commands:

```sh
verification/ordinary-message-rounds/run.sh /tmp/t3002-rerun
c++ -std=c++17 -Wall -Wextra -Werror verification/ordinary-multimatch/evidence/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t3002-header
/tmp/t3002-header verification/ordinary-multimatch/evidence/minimized.conf Pear
# repeat for PEAR, 'P e a r', Plum
cargo test -p modsec --locked --offline --test default_action_groups multimatch
cargo test -p modsec --locked --offline --test message_logging multimatch_round_messages
cargo test -p modsec --locked --offline --test request_fields value_transformation_rounds
cargo clippy -p modsec --locked --offline -- -D warnings
cargo +nightly fmt --all -- --check
```

Targeted results: 5 header/multiMatch tests, 5 message-round tests, and 2
ARGS-transformation-round tests passed. Clippy and nightly fmt passed. Native
client reports `ModSecurity v3.0.17 (Linux)`; raw environment and paired outputs
are stored alongside this report. All inputs are synthetic and local.

Remaining limits: this is not full target-family, chain/disruptive, audit/debug,
persistent-collection, or full v3.0.17 compatibility verification. No unsafe or
FFI code was changed; the native binary only used the existing external reference
installation for observations. This report makes no §6.4 safety clearance claim.
