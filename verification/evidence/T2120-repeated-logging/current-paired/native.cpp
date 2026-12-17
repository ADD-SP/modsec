#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <string>
int main(int argc,char**argv) {
 if(argc!=4) return 2;
 modsecurity::ModSecurity engine;
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"{\"load\":"<<loaded<<",\"runtime\":"<<std::quoted(engine.whoAmI())<<"}\n";
 if(loaded<0){std::cerr<<rules.getParserError();return 3;}
 std::ifstream inputs(argv[2]); std::string id,fruit;
 while(inputs>>id>>fruit){
  modsecurity::Transaction tx(&engine,&rules,id.c_str(),nullptr);
  int a=tx.processConnection("192.0.2.21",4123,"192.0.2.22",8080);
  int b=tx.processURI("/fruit/plum","GET","1.1");
  tx.addRequestHeader("Host","fruit.invalid");tx.addRequestHeader("X-Fruit",fruit.c_str());
  int c=tx.processRequestHeaders(),d=tx.processRequestBody();
  tx.addResponseHeader("Content-Type","text/plain");
  int e=tx.processResponseHeaders(200,"HTTP/1.1"),f=tx.processResponseBody();
  std::cout<<"{\"id\":"<<std::quoted(id)<<",\"setup\":["<<a<<','<<b<<','<<c<<','<<d<<','<<e<<','<<f<<"]}\n";
  for(int n=1;n<=3;n++){
   int result=tx.processLogging();
   std::cout<<"{\"id\":"<<std::quoted(tx.m_id)<<",\"step\":"<<n<<",\"call\":\"processLogging\",\"result\":"<<result<<",\"messages\":[";
   bool sep=false;for(const auto &m:tx.m_rulesMessages){
    if(sep) {std::cout<<',';} sep=true;
    std::cout<<"{\"rule\":"<<m.m_rule.m_ruleId<<",\"phase\":"<<m.getPhase()<<",\"message\":"<<std::quoted(m.m_message)<<",\"data\":"<<std::quoted(m.m_data)<<",\"match\":"<<std::quoted(m.m_match)<<"}";
   }
   std::cout<<"]}\n";
  }
 }
}
