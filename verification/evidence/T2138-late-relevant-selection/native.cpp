#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iterator>
int main(int argc, char **argv) {
 if(argc!=3) return 2;
 const std::string dir=argv[1], mode=argv[2];
 modsecurity::ModSecurity engine;
 std::cout << "VERSION\t" << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri((dir+"/"+mode+".conf").c_str());
 std::cout << "LOAD\t" << loaded << '\n';
 if(loaded<0) { std::cerr << rules.m_parserError.str(); return 3; }
 std::ifstream input(dir+"/inputs.tsv"); std::string line;
 while(std::getline(input,line)) {
  std::istringstream fields(line); std::string id,method,uri,fruit;
  std::getline(fields,id,'\t'); std::getline(fields,method,'\t'); std::getline(fields,uri,'\t'); std::getline(fields,fruit,'\t');
  modsecurity::Transaction tx(&engine,&rules,id.c_str(),nullptr);
  std::cout << "PHASE\t" << id << '\t' << tx.processConnection("198.51.100.61",7257,"198.51.100.62",8097) << '\t' << tx.processURI(uri.c_str(),method.c_str(),"1.1");
  tx.addRequestHeader("Host","fruit.invalid"); if(fruit!="-") tx.addRequestHeader("X-Harvest",fruit);
  std::cout << '\t' << tx.processRequestHeaders() << '\t' << tx.processRequestBody();
  tx.addResponseHeader("Content-Type","text/plain");
  std::cout << '\t' << tx.processResponseHeaders(202,"HTTP/1.1") << '\t' << tx.processResponseBody() << '\n';
  for(int call=1;call<=3;++call) {
   const int result=tx.processLogging();
   std::cout << "CALL\t" << id << '\t' << call << '\t' << result << '\t' << tx.m_rulesMessages.size() << '\n';
   for(const auto &m: tx.m_rulesMessages) std::cout << "MSG\t" << id << '\t' << call << '\t' << m.m_rule.m_ruleId << '\t' << m.m_message << '\t' << m.m_data << '\n';
   std::ifstream sink("/tmp/late2138/sink.log",std::ios::binary);
   std::ofstream snap(dir+"/native-"+mode+"-"+id+"-"+std::to_string(call)+".audit",std::ios::binary);
   snap << sink.rdbuf();
  }
 }
}
