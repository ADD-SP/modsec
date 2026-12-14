# Native v3.0.17 conditional IP collection order probe

Built-in reference environment: `pkg-config --modversion modsecurity` = 3.0.17. No modified upstream sources or live traffic. Inputs are the four neighboring Rust regression branches copied exactly into `*.rules`; ordinary labels and literal IPv4 keys only. Fresh `RulesSet` per file; three independent transactions (GET, POST, GET) from `198.51.100.81`, with state retained by the native engine across transactions.

Harness source is `/tmp/seq.cpp` (shown below); compiled with `g++ -std=c++17 /tmp/seq.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/seq`. Invocation: `/tmp/seq verification/gaps/native-ip-conditional/<file>.rules`.

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
int main(int argc,char**argv){modsecurity::ModSecurity e;modsecurity::RulesSet r;int n=r.loadFromUri(argv[1]);std::cout<<"load="<<n<<"\n"; for(auto m:{"GET","POST","GET"}){modsecurity::Transaction t(&e,&r,nullptr);t.processConnection("198.51.100.81",32123,"203.0.113.9",8080);t.processURI("/probe",m,"1.1");int rc=t.processRequestHeaders();modsecurity::ModSecurityIntervention x{};bool i=t.intervention(&x);std::cout<<m<<" rc="<<rc<<" intervention="<<i<<" status="<<(i?x.status:0)<<"\n";}}
```

Raw output:

```
===historical.rules
load=2
GET rc=1 intervention=0 status=0
POST rc=1 intervention=0 status=0
GET rc=1 intervention=1 status=420
===key-change.rules
load=3
GET rc=1 intervention=0 status=0
POST rc=1 intervention=0 status=0
GET rc=1 intervention=1 status=403
===tx004.rules
load=2
GET rc=1 intervention=0 status=0
POST rc=1 intervention=0 status=0
GET rc=1 intervention=1 status=420
===writer-reader.rules
load=2
GET rc=1 intervention=0 status=0
POST rc=1 intervention=0 status=0
GET rc=1 intervention=1 status=403
```

Observed: all four accept; a conditional POST writer does not trigger the later IP reader in that same POST, but subsequent GET sees the persisted value and is denied. In the key-change input the later GET sees key `.33`. This verifies only these literal-key synthetic cases and the native observation above; no claim about macros, GLOBAL, expiry, other collection selectors, or persistence backends. Prior TX-004 report remains preserved separately.
