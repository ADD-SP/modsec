# Fresh paired ordinary block/default comparison (#1339)

## Scope and provenance
Independent §5.1 comparison only, against exact main SHA `44ccd12406e7d321eedbd58e27714ca4a108b81d` (`git rev-parse HEAD` confirmed). This is distinct from PR #1339 head `97dd4b9af1ed2920e15185c3864c1100f52be24f` and is not a PR review. Read prior evidence `verification/gaps/evidence/T2785/REPORT.md`; selected a fresh positive/negative ordinary `SecRule REQUEST_METHOD` pair with explicit phase-1 deny/status default, not a standalone deny test. No repository files modified.

## Input
Both cases load the identical source:
```
SecRuleEngine On
SecDefaultAction "phase:1,deny,log,status:418"
SecRule REQUEST_METHOD "@streq POST" "id:28001,phase:1,block,msg:'paired block'"
SecAction "id:28002,phase:1,pass,msg:'after'"
```
Synthetic offline request `GET|POST /ordinary`, HTTP/1.1, loopback addresses, no headers or bodies. Positive is POST (rule matches); negative is GET. Exact `.conf`, `.frame`, `.native` output and Rust output are in accompanying evidence archive.

## Commands / versions
```
git rev-parse HEAD
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T2785/native.cpp -o /tmp/t2800-native $(pkg-config --cflags --libs modsecurity)
python3 /tmp/paired.py
/tmp/t2800-native < /tmp/t2800/hit.frame > /tmp/t2800/hit.native
/tmp/t2800-native < /tmp/t2800/miss.frame > /tmp/t2800/miss.native
cargo run -q -p modsec --example action_flow_probe --locked -- /tmp/t2800/hit.conf /tmp/t2800/miss.conf > /tmp/t2800/rust.out
```
Native reports runtime `ModSecurity v3.0.17 (Linux)`; pkg-config `3.0.17`, `-I/usr/local/include -lmodsecurity`. Rust/cargo from environment as reported by T2785: rustc 1.100.1, cargo 1.100.1. Appendix A source tar SHA noted in T2785 report. No instrumentation or network.

## Results
| Input | Native load | Native request_headers | Native status | Native messages | Rust load | Rust observable results |
|---|---|---|---:|---|---|---|
| POST matching | accepted (2 directives) | returned 1; intervention 418 | 418 | phase 1, rule 28001, disruptive, `paired block` | accepted | all five stages Continue, status/intervention absent; only phase 1 rule 28002 message `after` |
| GET nonmatching | accepted (2 directives) | returned 1; no intervention | 200 | phase 1, rule 28002, non-disruptive, `after` | accepted | all five stages Continue, status/intervention absent; phase 1 rule 28002 message `after` |

Conclusion: fresh positive control confirms a concrete incompatibility on this main revision: explicit `SecDefaultAction` deny/status 418 plus matching ordinary `block` is silently not enacted by Rust; native interrupts at request_headers with 418 and emits the disruptive matched-rule message. Negative behavior aligns on absence of intervention and continuation/message. This verifies loading, phase, intervention/status and message distinction; no claim about other variants or general parity. The native raw diagnostic/debug streams include nondeterministic timestamps; they are preserved unnormalized and not compared.
