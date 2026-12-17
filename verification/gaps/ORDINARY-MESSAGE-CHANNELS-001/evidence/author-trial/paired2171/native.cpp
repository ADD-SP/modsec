#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
struct Context {std::string id; std::string stage;};
static void logcb(void *data, const void *message) {
 auto &c=*static_cast<Context*>(data); auto &m=*static_cast<const modsecurity::RuleMessage*>(message);
 std::cout<<"SERVER\t"<<c.id<<'\t'<<c.stage<<'\t'<<m.m_rule.m_ruleId<<'\t'<<m.m_message<<'\t'<<m.m_data<<'\n';
}
static void view(modsecurity::Transaction &tx, const Context &c) {
 std::cout<<"VIEW\t"<<c.id<<'\t'<<c.stage<<'\t'<<tx.m_rulesMessages.size()<<'\n';
 for(const auto &m:tx.m_rulesMessages) std::cout<<"RETAINED\t"<<c.id<<'\t'<<c.stage<<'\t'<<m.m_rule.m_ruleId<<'\t'<<m.m_message<<'\t'<<m.m_data<<'\n';
 for(auto key:{"p1","p5"}) {auto v=tx.m_collections.m_tx_collection->resolveFirst(key);std::cout<<"TX\t"<<c.id<<'\t'<<c.stage<<'\t'<<key<<'\t'<<(v?*v:"-")<<'\n';}
}
int main(int argc,char **argv) {
 if(argc!=4)return 2;std::string dir=argv[1],mode=argv[2];
 modsecurity::ModSecurity engine; engine.setServerLogCb(logcb,modsecurity::RuleMessageLogProperty);
 std::cout<<"VERSION\t"<<engine.whoAmI()<<'\n'; modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri((dir+"/"+mode+".conf").c_str());std::cout<<"LOAD\t"<<loaded<<'\n';if(loaded<0){std::cerr<<rules.m_parserError.str();return 3;}
 std::ifstream input(dir+"/"+argv[3]);std::string line;
 while(std::getline(input,line)) {
  std::istringstream f(line);std::string id,method,uri,fruit;std::getline(f,id,'\t');std::getline(f,method,'\t');std::getline(f,uri,'\t');std::getline(f,fruit,'\t');
  Context c{id,"p1"};modsecurity::Transaction tx(&engine,&rules,id.c_str(),&c);
  auto connection=tx.processConnection("198.51.100.61",7257,"198.51.100.62",8097);auto ur=tx.processURI(uri.c_str(),method.c_str(),"1.1");
  tx.addRequestHeader("Host","fruit.invalid");tx.addRequestHeader("X-Harvest",fruit);auto rh=tx.processRequestHeaders();
  std::cout<<"PHASE\t"<<id<<"\tp1\t"<<connection<<'\t'<<ur<<'\t'<<rh<<'\n';view(tx,c);
  auto rb=tx.processRequestBody();tx.addResponseHeader("Content-Type","text/plain");auto sh=tx.processResponseHeaders(202,"HTTP/1.1");auto sb=tx.processResponseBody();std::cout<<"PHASE\t"<<id<<"\tlater\t"<<rb<<'\t'<<sh<<'\t'<<sb<<'\n';
  for(int call=1;call<=3;++call) {c.stage="p5-"+std::to_string(call);auto r=tx.processLogging();std::cout<<"PHASE\t"<<id<<'\t'<<c.stage<<'\t'<<r<<'\n';view(tx,c);
   std::ifstream sink(dir+"/sink.log",std::ios::binary);std::ofstream snap(dir+"/native-"+mode+"-"+id+"-"+std::to_string(call)+".audit",std::ios::binary);snap<<sink.rdbuf();
  }
 }
}
