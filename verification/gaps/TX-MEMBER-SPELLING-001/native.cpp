#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <cstdlib>
int main(int argc,char **argv) {
 if(argc!=2) return 2;
 modsecurity::ModSecurity ms; modsecurity::RulesSet rules;
 std::cout << "VERSION=" << ms.whoAmI() << "\n";
 int load=rules.loadFromUri(argv[1]);
 std::cout << "INPUT=" << argv[1] << " LOAD=" << load << "\n";
 if(load<0) { std::cout << "ERROR=" << rules.getParserError() << "\n"; return 0; }
 for(int i=0;i<2;++i) {
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  std::cout << "TX=" << i << " CONNECT=" << tx.processConnection("127.0.0.1",12345,"127.0.0.1",80) << "\n";
  std::cout << "URI=" << tx.processURI("/fruit","GET","1.1") << "\n";
  std::cout << "HEADERS=" << tx.processRequestHeaders() << "\n";
  std::cout << "BODY=" << tx.processRequestBody() << "\n";
  modsecurity::ModSecurityIntervention it{}; it.status=200;
  bool intervened=tx.intervention(&it);
  std::cout << "INTERVENTION=" << intervened << " STATUS=" << it.status << " DISRUPTIVE=" << it.disruptive << "\n";
  if(it.url) free(it.url);
  if(it.log) free(it.log);
  for(const auto &m:tx.m_rulesMessages)
   std::cout << "MSG id=" << m.m_rule.m_ruleId << " phase=" << m.getPhase() << " message=[" << m.m_message << "] data=[" << m.m_data << "]\n";
 }
}