#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <vector>
static void readback(modsecurity::Transaction& tx, const char* phase) {
  auto* c=tx.m_collections.m_tx_collection;
  for(const std::string& key: {std::string(""),std::string("fruit"),std::string("seed")}) {
    auto v=c->resolveFirst(key);
    std::vector<const modsecurity::VariableValue*> all;
    c->resolveSingleMatch(key,&all);
    std::cout << "readback " << phase << " key=" << std::quoted(key) << " present=" << bool(v) << " value=" << std::quoted(v?*v:"") << " count=" << all.size() << '\n';
    for(auto* item:all) {std::cout << "entry key=" << std::quoted(item->getKey()) << " value=" << std::quoted(item->getValue()) << '\n'; delete item;}
  }
}
int main(int argc,char** argv) {
  if(argc!=3) {std::cerr<<"usage: native RULES INPUT\n"; return 2;}
  modsecurity::ModSecurity ms;
  std::cout<<"runtime="<<ms.whoAmI()<<'\n';
  modsecurity::RulesSet rules;
  int loaded=rules.loadFromUri(argv[1]);
  std::cout<<"load="<<loaded<<" error="<<std::quoted(rules.getParserError())<<'\n';
  if(loaded<0)return 1;
  std::ifstream in(argv[2]); if(!in)return 2;
  std::string method,uri,version; int n=0;
  while(in>>method>>uri>>version) {
    std::cout<<"transaction="<<++n<<" method="<<method<<" uri="<<uri<<" version="<<version<<'\n';
    modsecurity::Transaction tx(&ms,&rules,nullptr);
    readback(tx,"fresh");
    // Deliberately no processConnection: this offline example supplies only a URI and method.
    int r=tx.processURI(uri.c_str(),method.c_str(),version.c_str());
    std::cout<<"processURI="<<r<<'\n';
    r=tx.processRequestHeaders(); std::cout<<"processRequestHeaders="<<r<<'\n';
    size_t order=0;
    for(const auto& m:tx.m_rulesMessages) std::cout<<"message order="<<++order<<" id="<<m.m_rule.m_ruleId<<" msg="<<std::quoted(m.m_message)<<" data="<<std::quoted(m.m_data)<<'\n';
    readback(tx,"after-request-headers");
  }
  if(!in.eof())return 2;
}
