Issue 2423 original fixture case 4 public-API controls

Source: /opt/modsecurity-3.0.17/test/test-cases/regression/issue-2423-msg-in-chain.json; repository copy: verification/chain-member-status/original.json (byte-identical; SHA-256 941922315483f677c22a9df012b0d2c8fac455a88c5f70fcac2f744549511af7). Input fields in input.json reproduce case 4 exactly. This is a benign local synthetic request.

Native control uses pristine system libmodsecurity v3.0.17:
  g++ -std=c++17 $(pkg-config --cflags modsecurity) verification/issue-2423/case-4/native_control.cpp -o /tmp/issue-2423-case4 $(pkg-config --libs modsecurity)
  /tmp/issue-2423-case4
Raw output: native.stdout; native result intervention=1 status=437.

Rust public API source: rust_control.rs. Executed the existing faithful permanent fixture case (not a new Cargo regression):
  cargo test -p modsec --test chained_rules issue_2423_tx_regex --locked -- --nocapture
Raw outputs: rust.stdout and rust.stderr. It fails as expected on this revision: Continue instead of Deny { status: 437, rule_id: 500065 }. No assertion was weakened or removed. A passing permanent regression is assigned to T-3080 production fix; this evidence-only PR does not claim a fix.
