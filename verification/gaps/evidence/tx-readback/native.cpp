#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
int main() {
  modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
  const char *src = "SecRuleEngine On\n"
    "SecAction \"id:918001,phase:1,pass,nolog,setvar:TX.fruit=apple\"\n"
    "SecRule TX:FRUIT \"@streq apple\" \"id:918002,phase:2,pass,nolog,setvar:TX.fruit=pear\"\n"
    "SecRule TX:fruit \"@streq pear\" \"id:918003,phase:2,deny,status:418\"\n";
  if (rules.load(src) < 0) { std::cerr << rules.getParserError() << '\n'; return 2; }
  modsecurity::Transaction tx(&engine, &rules, nullptr);
  tx.processRequestHeaders(); tx.processRequestBody();
  modsecurity::ModSecurityIntervention i{}; int rc=tx.intervention(&i);
  std::cout << "phase2-assignment-visible=" << (rc==1 && i.status==418) << "\n";
}
