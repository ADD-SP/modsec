#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <iomanip>
#include <vector>
#include <string>
int main(int argc, char **argv) {
 if(argc != 3) { std::cerr << "usage: client CONFIG URIS_FILE\n"; return 2; }
 modsecurity::ModSecurity engine;
 engine.setConnectorInformation("offline-fruit-measurement");
 std::cout << "whoami=" << engine.whoAmI() << "\n";
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout << "config=" << argv[1] << " loaded=" << loaded << " error=" << rules.getParserError() << "\n";
 if(loaded < 0) return 1;
 std::ifstream input(argv[2]);
 if(!input) return 3;
 std::string uri; size_t n=0;
 while(std::getline(input,uri)) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout << "case=" << ++n << " uri=" << std::quoted(uri) << "\n";
  int a=tx.processURI(uri.c_str(),"GET","1.1");
  std::vector<const modsecurity::VariableValue*> bare,keyed;
  tx.m_variableArgsGet.resolve(&bare);
  tx.m_variableArgsGet.resolve("fruit",&keyed);
  for(auto label : {"bare","keyed"}) {
   std::cout << "lookup_" << label << "=";
   for(auto v : (std::string(label)=="bare"?bare:keyed))
    std::cout << "[" << v->getKey() << "=" << v->getValue() << "]";
   std::cout << "\n";
  }
  auto first=tx.m_variableArgsGet.resolveFirst("fruit");
  std::cout << "lookup_first=" << (first ? *first : "<absent>") << "\n";
  for(auto v:bare) delete v;
  for(auto v:keyed) delete v;
  int b=tx.processRequestHeaders();
  auto trace=tx.m_collections.m_tx_collection->resolveFirst("trace");
  std::cout << "phase_returns=" << a << "," << b << " trace=" << (trace ? *trace : "<absent>") << "\n";
  for(const auto &msg:tx.m_rulesMessages)
   std::cout << "retained id=" << msg.m_rule.m_ruleId << " message=" << std::quoted(msg.m_message)
    << " data=" << std::quoted(msg.m_data) << "\n";
  modsecurity::ModSecurityIntervention it{};
  it.status=200;
  std::cout << "intervention=" << tx.intervention(&it) << " status=" << it.status << "\n";
  free(it.url); free(it.log);
 }
}
