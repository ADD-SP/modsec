#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <iomanip>
int main(int argc, char **argv) {
 if(argc!=2) return 2;
 modsecurity::ModSecurity engine;
 modsecurity::RulesSet rules;
 std::cout << "runtime=" << engine.whoAmI() << "\nconfig=" << argv[1] << "\n";
 int loaded=rules.loadFromUri(argv[1]);
 std::cout << "load=" << loaded << " errors=" << std::quoted(rules.getParserError()) << "\n";
 if(loaded<0) return 0;
 struct Input {const char *uri,*fruit,*binding;};
 Input inputs[]={{"/read","","melon"},{"/read","melon","melon"},{"/read","","melon"},{"/read","plum","plum"},{"/read","","plum"},{"/read","","pear"},{"/seed","melon","melon"},{"/read","","melon"}};
 int n=0;
 for(auto input: inputs) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout << "tx=" << ++n << " uri=" << input.uri << " fruit=" << std::quoted(input.fruit) << " binding=" << input.binding;
  std::cout << " uri_result=" << tx.processURI(input.uri,"GET","1.1");
  tx.addRequestHeader("X-Fruit-Binding",input.binding);
  if(*input.fruit) tx.addRequestHeader("X-Fruit-Key",input.fruit);
  std::cout << " headers_result=" << tx.processRequestHeaders();
  modsecurity::ModSecurityIntervention intervention{};
  intervention.status=200;
  bool active=tx.intervention(&intervention);
  std::cout << " intervention=" << active << " status=" << intervention.status << " messages=" << tx.m_rulesMessages.size() << "\n";
  for(const auto &m: tx.m_rulesMessages) std::cout << " retained id=" << m.m_rule.m_ruleId << " message=" << std::quoted(m.m_message) << " data=" << std::quoted(m.m_data) << "\n";
 }
}
