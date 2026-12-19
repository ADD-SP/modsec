# IP-001 independent paired verification (2026-12-19)

## Pin and method

- Repository HEAD under test: `3cb466752ea054b33c1f8bca92124994db54e017` (includes integrated fix `937bdcc33`).
- Rules and native probe are the existing files in `verification/reference-regression/`; rule SHA-256 values below.
- Native: installed unmodified ModSecurity `pkg-config --modversion modsecurity` => `3.0.17`; compiled existing public-API probe against it. No source instrumentation.
- Rust: temporary example invoked public `Engine.load` and `RuleSet::transaction(Request::with_uri(...).with_remote_addr(...).with_remote_port(...).with_server_addr(...).with_server_port(...))`, followed by `Transaction::process_request_headers`; source removed after testing. Same six rule files and transaction values were passed to both.
- Request for every case: `GET /probe`, remote `198.51.100.71:32123`, server `203.0.113.9:8080`, no headers/body.

## Reproduction commands

From repository root:

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 verification/reference-regression/ip-order-probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ip-probe
for x in verification/reference-regression/ip-order-{same,separate,reversed,untouched,prior-key,unbound-write}.rules; do echo "file=$x"; /tmp/ip-probe "$x"; done
cp verification/reference-regression/ip-order-rust-probe.rs crates/modsec/examples/ip_independent_probe.rs
cargo run -p modsec --example ip_independent_probe --locked -- verification/reference-regression/ip-order-{same,separate,reversed,untouched,prior-key,unbound-write}.rules
rm crates/modsec/examples/ip_independent_probe.rs
cargo test -p modsec --lib same_rule_initcol_is_not_visible_to_setvar_until_the_next_rule --locked
cargo test -p modsec --lib later_initcol_does_not_discard_ip_write_to_previously_active_key --locked
```

The temporary Cargo example was populated exactly from the retained source `verification/reference-regression/ip-order-rust-probe.rs`, then removed. It iterates the given paths, loads each with `Engine.load`, opens the transaction above, processes request headers, and prints `file`, debug `Outcome`, and status (zero for non-Deny). The two focused tests each passed (1 passed, 0 failed).

## Raw paired outcomes

Native probe output:

```text
3.0.17
file=verification/reference-regression/ip-order-same.rules
load=2
request_headers_rc=1 intervention=0 status=0
file=verification/reference-regression/ip-order-separate.rules
load=3
request_headers_rc=1 intervention=1 status=419
file=verification/reference-regression/ip-order-reversed.rules
load=3
request_headers_rc=1 intervention=0 status=0
file=verification/reference-regression/ip-order-untouched.rules
load=2
request_headers_rc=1 intervention=0 status=0
file=verification/reference-regression/ip-order-prior-key.rules
load=4
request_headers_rc=1 intervention=1 status=419
file=verification/reference-regression/ip-order-unbound-write.rules
load=3
request_headers_rc=1 intervention=0 status=0
```

Rust public API output:

```text
file=verification/reference-regression/ip-order-same.rules outcome=Continue status=0
file=verification/reference-regression/ip-order-separate.rules outcome=Deny { status: 419, rule_id: 73213 } status=419
file=verification/reference-regression/ip-order-reversed.rules outcome=Continue status=0
file=verification/reference-regression/ip-order-untouched.rules outcome=Continue status=0
file=verification/reference-regression/ip-order-prior-key.rules outcome=Deny { status: 419, rule_id: 74104 } status=419
file=verification/reference-regression/ip-order-unbound-write.rules outcome=Continue status=0
```

| Case | Native | Rust | Result |
|---|---|---|---|
| Original: same-rule initcol + setvar; later read | no intervention | Continue | agree |
| Separate ordered initcol then write/read | intervention 419 | Deny 419 | agree |
| Reversed rule order | no intervention | Continue | agree |
| Initcol, no write | no intervention | Continue | agree |
| Previously active key preserved while another key is initialized | intervention 419 | Deny 419 | agree |
| Write while unbound then later initcol/read | no intervention | Continue | agree |

## Input hashes

```text
5fc639302434347fe729dd5dce8827428bf5d6200f43485c9f8954606ae2cda8  verification/reference-regression/ip-order-prior-key.rules
4f0c7e5304a8d8db1a19276c8ea5394028db6cb1d2f88773c23897a4d40065f5  verification/reference-regression/ip-order-probe.cpp
15c537684b969804de15fa8e363b9783e9d8767b6248a14a9fb8b8fe6f0acf26  verification/reference-regression/ip-order-rust-probe.rs
93417bf76b48421084bc5f20abdf7ef30b50122ab3f75544c1aecb8d5679f69f  verification/reference-regression/ip-order-reversed.rules
22b6b0c9d854cbe920fdb9e66567be58e2739ff2526f18d90efee27abc0c51dc  verification/reference-regression/ip-order-same.rules
6b4ae29a0752daf4d6d7cd9335177a98fd36efdca18bf0260ff5fedc407e47c8  verification/reference-regression/ip-order-separate.rules
724eb6d3b74d664ff6d1ab09b37e9568e170901089f20c97ba86cac033fbaf3c  verification/reference-regression/ip-order-unbound-write.rules
8f0a5df90b2320fe9bdf55ec1148f41ec241af81684edf911c3664d116f3ff3c  verification/reference-regression/ip-order-untouched.rules
```

This establishes agreement for the six listed one-transaction scenarios on the pinned code and installed reference only; it does not establish persistence, expiry, backend/restart behavior, or general IP collection compatibility.
