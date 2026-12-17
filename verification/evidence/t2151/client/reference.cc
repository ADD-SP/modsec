#include <iostream>
#include <fstream>
#include <sstream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc,char **argv) {
 if(argc != 3) return 2;
 modsecurity::ModSecurity ms; modsecurity::RulesSet rules;
 std::cerr << "VERSION " << ms.whoAmI() << "\n";
 int load=rules.loadFromUri(argv[1]);
 std::cout << "LOAD " << (load < 0 ? "REJECT" : "ACCEPT") << "\n";
 if(load<0) {std::cout << "ERROR " << rules.m_parserError.str() << "\n"; return 0;}
 std::ifstream inputs(argv[2]); std::string method,uri,version; int index=0;
 while(inputs >> method >> uri >> version) {
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  int u=tx.processURI(uri.c_str(),method.c_str(),version.c_str());
  int h=tx.processRequestHeaders();
  std::cout << "TX " << index++ << " " << method << " " << uri << " URI " << u << " HEADERS " << h << "\n";
  for(const auto &m:tx.m_rulesMessages) std::cout << "MSG " << m.m_message << " DATA " << m.m_data << "\n";
 }
}
