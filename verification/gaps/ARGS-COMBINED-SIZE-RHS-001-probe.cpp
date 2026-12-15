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

