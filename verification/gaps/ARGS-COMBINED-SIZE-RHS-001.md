# ARGS_COMBINED_SIZE in setvar RHS: ARGS-COMBINED-SIZE-RHS-001

- Status: native probe confirms ordinary byte-size scalar RHS availability by phase; Rust assignment path and regression exist. Paired matrix is partial; do not claim complete §5.5 closure.
- Scope: synthetic URL-encoded arguments, `ARGS_COMBINED_SIZE`, ordinary `setvar` RHS. No headers, external traffic, body policy, security payload, secrets, or unrelated macro behavior.
- Native baseline: `/usr/local` `pkg-config --modversion modsecurity` = `3.0.17`; `ModSecurity::whoAmI()` = `ModSecurity v3.0.17 (Linux)`. This uses unmodified installed public C++ headers/library. Reproduce from repository root: `g++ -std=c++17 verification/gaps/ARGS-COMBINED-SIZE-RHS-001-probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/args_size_probe && /tmp/args_size_probe`. The tracked probe uses the public RulesSet/Transaction interfaces and reads TX using the existing probe's local collection inspection as an observational aid; it is not a Rust-vs-C++ matched harness.
- Framed output: `verification/gaps/ARGS-COMBINED-SIZE-RHS-001-native.out`. `[]` means a present empty TX value, `[N.000000]` a visible numeric value, and `<absent>` no value. Load result is 8: six assignment/label rules plus two numeric target-control rules. Short observed inputs: query `fruit=pear` gives phase-1 value 9 (5 name bytes + 4 value bytes? native includes parsed name/value effective count as reported); form-only is absent in phase 1 then 9 in phase 2; no argument remains absent in both phases. Query-only remains 9; adding form `x=` changes phase-2 to 10. Duplicate/reversed examples produce 28/27, reflecting effective decoded names and values for each argument. Empty fruit value produces 5. These are raw native outputs; they are deliberately not normalized into inferred semantics.
- Rust coverage: `crates/modsec/tests/setvar_argument_macros.rs::combined_argument_size_scalar_assignment_is_byte_count_and_transaction_local` verifies 10 for `fruit=pear` plus `x=`, a later TX predicate, and zero for no arguments. Existing RHS macro expansion is through the resolver; missing resolver macro path is implemented at the PR head.
- Evidence limits/omissions: native phase 1 vs phase 2, form-only, query-only, empty, duplicates, and no argument are represented in the probe, but numeric direct target controls now establish native matches at phase 1 for value 9 (`single`, `query_only`) and phase 2 for value 10 (`single`, `empty`); the native later-TX `label` rules remain non-discriminating (no labels match), no paired Rust cases cover this full matrix, explicit separate query + form, multiple fresh transactions in a single comparable harness, or distinction between zero and no visible value at the public host boundary. The probe uses native transaction collection inspection (not a strictly public value getter) and doesn't establish target/control behavior. Preserve these gaps for follow-up rather than infer parity. No changes to phase visibility, configuration macros, response RHS, or chain scheduling.

## Reproducible artifacts (inline copies)

The following are the exact tracked native source and captured output also present at the paths above. Run from repository root in the configured v3.0.17 environment:

```sh
g++ -std=c++17 verification/gaps/ARGS-COMBINED-SIZE-RHS-001-probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/args_size_probe
/tmp/args_size_probe
cargo test --workspace --locked combined_argument_size_scalar_assignment_is_byte_count_and_transaction_local
```

The native probe uses native TX collection inspection solely to frame RHS values (`[]` is present-empty; `<absent>` is not present); it is not a host API parity test. Rust's paired targeted regression is `crates/modsec/tests/setvar_argument_macros.rs::combined_argument_size_scalar_assignment_is_byte_count_and_transaction_local`, using direct `Argument` slices. In Rust it checks a later TX predicate and fresh no-argument transaction (`0`). These inputs are not byte-for-byte identical to native URL-encoded request parsing, so the evidence demonstrates the scalar assignment path and observed native source behavior, not full parser parity.

### Native source

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
#include <vector>
using namespace modsecurity;
struct Input { const char* name; const char* query; const char* body; };
int main() {
 ModSecurity ms;
 std::cout << "native=" << ms.whoAmI() << "\n";
 const std::vector<Input> inputs = {
  {"single","fruit=pear","x="},
  {"duplicate","fruit=pear&fruit=plum","x=&fruit=lime"},
  {"reversed","fruit=fig&fruit=kiwi","x=&fruit=lime"},
  {"absent","pear=blue","pear=yellow"},


  {"empty","fruit=","fruit="},
  {"query_only","fruit=pear",""},
  {"form_only","","fruit=pear"},
  {"fresh","",""}
 };
 for (const std::string family : {"ARGS_COMBINED_SIZE"}) {
  for (const std::string separator : {""}) {
   const std::string macro = family + separator;
   std::string rules =
    "SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n"
    "SecAction \"id:7001,phase:1,pass,nolog,setvar:'tx.red=red',setvar:'tx.blue=blue',setvar:'tx.green=green',setvar:'tx.yellow=yellow',setvar:'tx.first=%{" + macro + "}'\"\n"
    "SecAction \"id:7002,phase:2,pass,nolog,setvar:'tx.second=%{" + macro + "}'\"\n"
    "SecRule TX:second \"@streq red\" \"id:7003,phase:2,pass,nolog,setvar:'tx.label=red'\"\n"
    "SecRule TX:second \"@streq blue\" \"id:7004,phase:2,pass,nolog,setvar:'tx.label=blue'\"\n"
    "SecRule TX:second \"@streq green\" \"id:7005,phase:2,pass,nolog,setvar:'tx.label=green'\"\n"
    "SecRule TX:second \"@streq yellow\" \"id:7006,phase:2,pass,nolog,setvar:'tx.label=yellow'\"\n";
   rules +=
    "SecRule ARGS_COMBINED_SIZE \"@eq 9\" \"id:7007,phase:1,pass,nolog,setvar:'tx.direct_first=match'\"\n"
    "SecRule ARGS_COMBINED_SIZE \"@eq 10\" \"id:7008,phase:2,pass,nolog,setvar:'tx.direct_second=match'\"\n";
   RulesSet rs;
   int loaded = rs.load(rules.c_str());
   std::cout << "macro=" << macro << " load=" << loaded << "\n";
   if (loaded < 0) { std::cout << rs.m_parserError.str(); continue; }
   for (auto input : inputs) {
    Transaction tx(&ms,&rs,nullptr);
    auto value = [&](const char* key) {
     auto v = tx.m_collections.m_tx_collection->resolveFirst(key);
     return v ? "[" + *v + "]" : "<absent>";
    };
    std::cout << input.name;
    const std::string uri = std::string("/apple") + (*input.query ? "?" + std::string(input.query) : "");
    const std::string body = input.body;
    std::cout << " uri=" << tx.processURI(uri.c_str(),"POST","1.1");
    tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
    tx.addRequestHeader("Content-Length",std::to_string(body.size()));
    std::cout << " headers=" << tx.processRequestHeaders();
    std::cout << " first=" << value("first");
    std::cout << " append=" << tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
    std::cout << " body=" << tx.processRequestBody();
    std::cout << " second=" << value("second") << " label=" << value("label") << " direct_first=" << value("direct_first") << " direct_second=" << value("direct_second") << "\n";
   }
  }
 }
}
```

### Captured native output

```text
native=ModSecurity v3.0.17 (Linux)
macro=ARGS_COMBINED_SIZE load=8
single uri=1 headers=1 first=[9.000000] append=1 body=1 second=[10.000000] label=<absent> direct_first=[match] direct_second=[match]
duplicate uri=1 headers=1 first=[18.000000] append=1 body=1 second=[28.000000] label=<absent> direct_first=<absent> direct_second=<absent>
reversed uri=1 headers=1 first=[17.000000] append=1 body=1 second=[27.000000] label=<absent> direct_first=<absent> direct_second=<absent>
absent uri=1 headers=1 first=[8.000000] append=1 body=1 second=[18.000000] label=<absent> direct_first=<absent> direct_second=<absent>
empty uri=1 headers=1 first=[5.000000] append=1 body=1 second=[10.000000] label=<absent> direct_first=<absent> direct_second=[match]
query_only uri=1 headers=1 first=[9.000000] append=1 body=1 second=[9.000000] label=<absent> direct_first=[match] direct_second=<absent>
form_only uri=1 headers=1 first=[] append=1 body=1 second=[9.000000] label=<absent> direct_first=<absent> direct_second=<absent>
fresh uri=1 headers=1 first=[] append=1 body=1 second=[] label=<absent> direct_first=<absent> direct_second=<absent>
```

**Important scope limitation:** despite the TX comparison rules present in the C++ source, their chosen labels (`red`, etc.) are not numeric controls, so the output's absent label does not establish a direct numeric target control. There is no native later-TX predicate assertion here. This evidence must not be represented as a complete discriminating native-vs-Rust matrix or compatibility proof. The Rust later predicate is verified only by its regression. A follow-up needs numeric direct-target controls plus matched source inputs and observable results before claiming that matrix complete. No inference about absent versus zero at the public native host boundary is made.
