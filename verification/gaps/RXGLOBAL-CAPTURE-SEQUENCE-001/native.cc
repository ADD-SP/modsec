#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstdlib>
#include <iostream>
#include <string>
int main() {
 std::cout << modsecurity::ModSecurity().whoAmI() << '\n';
 for (const auto op : {"@rx", "@rxGlobal"}) for (const bool grouped : {false,true}) for (const bool deny : {false,true}) {
  modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
  const std::string source = "SecRuleEngine On\nSecRule REQUEST_URI \"" + std::string(op) + (grouped ? " (apple|pear)" : " apple|pear") + "\" \"id:98101,phase:1,pass,capture,log,msg:'word',setvar:TX.hit=+1\"\nSecRule &TX:4 \"@eq 0\" \"id:98102,phase:1,pass,nolog,setvar:TX.missing=1\"\nSecRule TX:2 \"@streq pear\" \"id:98103,phase:1," + (deny ? "deny,status:418" : "pass") + ",log,msg:'later',setvar:TX.later=1\"\n";
  int loaded=rules.load(source.c_str());
  for (const auto uri : {"/apple-pear", "/pear", "/plum", "/apple-pear"}) {
   modsecurity::Transaction tx(&engine,&rules,nullptr);
   int parsed=tx.processURI(uri,"GET","1.1"), headers=tx.processRequestHeaders();
   modsecurity::ModSecurityIntervention intervention{}; intervention.status=200;
   bool interrupted=tx.intervention(&intervention);
   std::cout << op << " grouped=" << grouped << " deny=" << deny << " uri=" << uri << " load=" << loaded << " parsed=" << parsed << " headers=" << headers << " status=" << intervention.status << " interrupted=" << interrupted;
   for (const auto key : {"0","1","2","3","4","hit","missing","later"}) {
    auto value=tx.m_collections.m_tx_collection->resolveFirst(key);
    std::cout << " " << key << "=" << (value ? *value : "<absent>");
   }
   std::cout << " messages=" << tx.m_rulesMessages.size() << '\n';
   std::free(intervention.url); std::free(intervention.log);
  }
 }
}
