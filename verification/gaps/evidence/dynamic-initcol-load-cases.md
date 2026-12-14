# Dynamic `initcol:ip` load-case oracle record

Scope is limited to three benign synthetic rules against the installed public ModSecurity API (verified by `pkg-config --modversion modsecurity` => `3.0.17`) and corresponding Rust public-API regressions. No CRS transactions, network, or user/session data.

Command:

```sh
g++ -std=c++17 -O0 -g verification/gaps/evidence/dynamic-initcol-load-cases.cpp -o /tmp/loadprobe $(pkg-config --cflags --libs modsecurity)
/tmp/loadprobe
```

The probe constructs one fresh `RulesSet` per rule, prints load result/parser diagnostic, and, on successful load, runs one synthetic transaction through connection, URI, request headers, and intervention inspection. The missing-source case supplies no remote-address text (empty string); malformed text is `192.0.2.256`.

Native stdout:

```text
missing load=1 error=
conn=1 uri=1 headers=1 intervention=0 status=0 disruptive=0
malformed load=1 error=
conn=1 uri=1 headers=1 intervention=0 status=0 disruptive=0
bad syntax load=-1 error=Rules error. File: <<reference missing or not informed>>. Line: 2. Column: 52. Expecting an action, got:  initcol:ip,pass,nolog"
```

Exact tested native rules:

```apache
SecRuleEngine On
SecAction "id:912020,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog"
```

```apache
SecRuleEngine On
SecAction "id:912023,phase:1,initcol:ip=192.0.2.256,pass,nolog"
```

```apache
SecRuleEngine On
SecAction "id:912013,phase:1,initcol:ip,pass,nolog"
```

The matching Rust cases run via:

```sh
cargo test -p modsec --test dynamic_initcol --locked dynamic_initcol_missing_input_does_not_bind_and_malformed_keys_reject
cargo test -p modsec --test dynamic_initcol --locked malformed_ipv4_text_is_accepted_as_a_nonempty_collection_key
```

Observed Rust results: missing source loads, returns `Continue`, and leaves `ip_collection_key()` as `None`; malformed dotted text loads, returns `Continue`, and yields `Some("192.0.2.256")`; missing assignment delimiter fails load. These are matched load/phase/intervention outcomes to the extent exposed by the APIs. Native's `intervention=0/status=0/disruptive=0` is the corresponding no-intervention observation; its public harness here does not inspect the internal collection key, so this is not a claim about key-content equivalence. Error wording is not compared. Probe C++ source is retained at `verification/gaps/evidence/dynamic-initcol-load-cases.cpp`.
