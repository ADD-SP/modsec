#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc, char **argv) {
 modsecurity::ModSecurity engine;
 std::cout << engine.whoAmI() << '\n';
 std::string target = argc > 1 ? argv[1] : "ARGS";
 std::string rules = "SecRuleEngine On\nSecRule " + target + " \"@contains rose\" \"id:260601,phase:1,pass,log,t:none,msg:garden,logdata:'direct=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}',setvar:TX.n=+1,setvar:'TX.path=%{TX.path}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}'\"\nSecAction \"id:260602,phase:1,pass,log,msg:readback,logdata:'n=%{TX.n};path=%{TX.path}'\"\n";
 modsecurity::RulesSet rs;
 if(rs.load(rules.c_str()) < 0) { std::cerr << rs.m_parserError.str(); return 1; }
 for (int i=2;i<argc;++i) {
  modsecurity::Transaction tx(&engine,&rs,nullptr);
  std::cout << "URI " << argv[i] << '\n';
  tx.processURI(argv[i],"GET","1.1"); tx.addRequestHeader("Host","garden.test");
  tx.processRequestHeaders();
  for(auto &m:tx.m_rulesMessages) std::cout<<m.m_message<<" data="<<m.m_data<<" reference="<<m.m_reference<<'\n';
  modsecurity::ModSecurityIntervention it = {0,0,nullptr,nullptr,0};
  std::cout << "intervention=" << tx.intervention(&it) << '\n';
 }
}
