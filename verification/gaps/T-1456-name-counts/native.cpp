#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
void dump(modsecurity::Transaction &tx, const char *stage) {
 std::cout << "retained " << stage << " " << tx.m_rulesMessages.size() << "\n";
 for (const auto &m:tx.m_rulesMessages) std::cout << "message " << m.m_rule.m_ruleId << " |" << m.m_message << "| |" << m.m_data << "|\n";
}
int main(int argc,char **argv) {
 modsecurity::ModSecurity engine;
 std::cout << "version " << engine.whoAmI() << "\n";
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"load "<<loaded<<" "<<rules.m_parserError.str()<<"\n";
 if(loaded<0)return 0;
 std::ifstream inputs(argv[2]); std::string line;
 while(std::getline(inputs,line)) {
  size_t a=line.find('\t'),b=line.find('\t',a+1);
  auto label=line.substr(0,a),uri=line.substr(a+1,b-a-1),body=line.substr(b+1);
  std::cout<<"case "<<label<<" uri="<<uri<<" body="<<body<<"\n";
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"connection "<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
  std::cout<<"uri "<<tx.processURI(uri.c_str(),"POST","1.1")<<"\n";
  tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
  tx.addRequestHeader("Content-Length",std::to_string(body.size()));
  std::cout<<"phase1 "<<tx.processRequestHeaders()<<"\n"; dump(tx,"p1");
  std::cout<<"append "<<tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size())<<"\n";
  std::cout<<"phase2 "<<tx.processRequestBody()<<"\n"; dump(tx,"p2"); dump(tx,"reread-p2");
 }
}
