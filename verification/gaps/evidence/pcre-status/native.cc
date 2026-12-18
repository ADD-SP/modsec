#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <fstream>
#include <string>
int main() {
 std::cout << modsecurity::ModSecurity().whoAmI() << '\n';
 for (const auto config : {"", "SecPcreMatchLimit 1000\nSecPcreMatchLimitRecursion 1000\n"}) {
  modsecurity::ModSecurity engine;
  modsecurity::RulesSet rules;
  std::string source = "SecRuleEngine On\n" + std::string(config);
  int id = 74000;
  for (int phase : {1,2}) {
   for (const auto point : {"before", "after"}) {
    if (std::string(point) == "after") source += "SecRule REQUEST_URI \"@rx ^/pear$\" \"id:" + std::to_string(++id) + ",phase:" + std::to_string(phase) + ",pass,nolog,setvar:tx.hit=1\"\n";
    for (const auto name : {"MSC_PCRE_ERROR", "MSC_PCRE_LIMITS_EXCEEDED"}) {
     auto key = std::string(point) + std::to_string(phase) + name;
     source += "SecAction \"id:" + std::to_string(++id) + ",phase:" + std::to_string(phase) + ",pass,nolog,setvar:tx." + key + "=v%{" + name + "}z\"\n";
     source += "SecRule &" + std::string(name) + " \"@eq 1\" \"id:" + std::to_string(++id) + ",phase:" + std::to_string(phase) + ",pass,nolog,setvar:tx.count" + key + "=1\"\n";
     source += "SecRule " + std::string(name) + " \"@rx ^$\" \"id:" + std::to_string(++id) + ",phase:" + std::to_string(phase) + ",pass,nolog,setvar:tx.empty" + key + "=1\"\n";
    }
   }
  }
  std::ofstream(std::string("verification/gaps/evidence/pcre-status/") + (*config ? "explicit.conf" : "default.conf")) << source;
  auto loaded = rules.load(source.c_str());
  std::cout << "config=" << (*config ? "explicit" : "default") << " load=" << loaded << '\n';
  if (loaded < 0) { std::cout << rules.getParserError(); return 1; }
  for (const auto uri : {"/pear", "/fig", "/pear"}) {
   modsecurity::Transaction tx(&engine,&rules,nullptr);
   tx.processURI(uri,"GET","1.1");
   auto p1=tx.processRequestHeaders(); auto p2=tx.processRequestBody();
   std::cout << "uri=" << uri << " phase1=" << p1 << " phase2=" << p2;
   for (int phase : {1,2}) for (const auto point : {"before", "after"}) for (const auto name : {"MSC_PCRE_ERROR", "MSC_PCRE_LIMITS_EXCEEDED"}) {
    auto key=std::string(point)+std::to_string(phase)+name;
    for (const auto prefix : {"", "count", "empty"}) {
     auto value=tx.m_collections.m_tx_collection->resolveFirst(std::string(prefix)+key);
     std::cout << ' ' << prefix << key << '=' << (value ? *value : "<absent>");
    }
   }
   std::cout << '\n';
  }
 }
}
