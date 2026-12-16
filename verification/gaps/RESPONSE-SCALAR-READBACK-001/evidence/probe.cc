#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collections.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iomanip>
std::string hex(const std::string &s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setw(2)<<std::setfill('0')<<(int)c;return o.str();}
void snap(modsecurity::Transaction&t,const std::string&label,const std::string&phase){
 std::cout<<"SNAP "<<label<<" "<<phase<<"\n";
 for(auto p:{&t.m_variableResponseStatus,&t.m_variableResponseProtocol}) {
  auto v=p->resolveFirst(); std::cout<<"FIELD "<<p->m_name<<" resolveFirst="<<(v?hex(*v):"None")<<" evaluate="<<hex(*p->evaluate())<<"\n";
 }
 for(auto k:{"p30","p31","p40","p41"}){auto v=t.m_collections.m_tx_collection->resolveFirst(k);std::cout<<"TX "<<k<<" "<<(v?hex(*v):"None")<<"\n";}
 for(auto&m:t.m_rulesMessages)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<hex(m.m_message)<<" "<<hex(m.m_data)<<" phase="<<m.getPhase()<<"\n";
}
int main(int argc,char**argv){
 if(argc!=2)return 2; std::string dir=argv[1];
 modsecurity::ModSecurity engine; std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 modsecurity::RulesSet rules; int loaded=rules.loadFromUri((dir+"/rules.conf").c_str());std::cout<<"LOAD "<<loaded<<" errors="<<rules.getParserError()<<"\n";if(loaded<0)return 3;
 std::ifstream f(dir+"/cases.tsv");std::string l;
 while(std::getline(f,l)){
 std::istringstream is(l);std::string label,h;int status,update;is>>label>>status>>h>>update;std::string protocol;
 if(h!="-")for(size_t i=0;i<h.size();i+=2)protocol.push_back((char)std::stoi(h.substr(i,2),nullptr,16));
 modsecurity::Transaction t(&engine,&rules,nullptr);snap(t,label,"fresh");
 std::cout<<"CONNECT "<<t.processConnection("127.0.0.1",12000,"127.0.0.1",80)<<"\n";
 std::cout<<"URI "<<t.processURI("/apple","GET","1.1")<<"\n";
 std::cout<<"PHASE1 "<<t.processRequestHeaders()<<"\nPHASE2 "<<t.processRequestBody()<<"\n";
 std::cout<<"HEADER "<<t.addResponseHeader("Content-Type","text/plain")<<"\n";
 snap(t,label,"before-phase3");
 std::cout<<"PHASE3 "<<t.processResponseHeaders(status,protocol)<<"\n";snap(t,label,"phase3");
 if(update){std::cout<<"UPDATE "<<t.updateStatusCode(update)<<"\n";snap(t,label,"updated");}
 std::cout<<"BODY "<<t.appendResponseBody((const unsigned char*)"apple",5)<<"\nPHASE4 "<<t.processResponseBody()<<"\n";snap(t,label,"phase4");
 std::cout<<"PHASE5 "<<t.processLogging()<<"\n";snap(t,label,"phase5");
 }
 modsecurity::Transaction t(&engine,&rules,nullptr);snap(t,"final-fresh","fresh");
}
