# T-3431 initcol/assignment ordering exclusion evidence

## Scope

This is a narrow phase-1 exclusion measurement, not a claim of full native compatibility. It tests standalone `SecAction` action ordering for two IP key selections around an ordinary IP assignment, and whether either candidate key causes a later rule to deny. It does not test chains, multiMatch, internal collection state, or other collection kinds.

## Input

The exact reusable fixture is [`verification/reference-regression/fixtures/T3431-initcol-order.rules`](../reference-regression/fixtures/T3431-initcol-order.rules):

```apache
SecRuleEngine On
SecAction "id:987001,phase:1,initcol:ip=198.51.100.71,setvar:IP.marker=first,initcol:ip=198.51.100.72,pass,nolog"
SecRule IP:marker "@streq first" "id:987002,phase:1,deny,status:419"
SecRule IP:marker "@streq last" "id:987003,phase:1,deny,status:420"
```

Synthetic transaction: GET `/probe`, remote `198.51.100.71:32123`, server `203.0.113.9:8080`.

## Commands and raw results

Official unmodified locally installed ModSecurity (`pkg-config --modversion modsecurity` = 3.0.17):

```sh
g++ -std=c++17 verification/reference-regression/ip-order-probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/initcol-probe
/tmp/initcol-probe verification/reference-regression/fixtures/T3431-initcol-order.rules
```

```text
load=3
request_headers_rc=1 intervention=0 status=0
```

Rust public API. The checked-in probe source is copied to Cargo's example path so the invocation is reproducible without changing the Rust source:

```sh
mkdir -p crates/modsec/examples
cp verification/reference-regression/ip-order-rust-probe.rs crates/modsec/examples/t3431_probe.rs
cargo run -p modsec --example t3431_probe -- verification/reference-regression/fixtures/T3431-initcol-order.rules
```

```text
file=verification/reference-regression/fixtures/T3431-initcol-order.rules outcome=Continue status=0
```

The two downstream deny predicates did not fire on either side. This gives no evidence to justify changing current deferred initcol binding behavior; it excludes only this standalone IP action ordering and observable outcome. No implementation change is made on the basis of this measurement.
