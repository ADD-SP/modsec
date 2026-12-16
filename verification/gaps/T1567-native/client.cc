#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
#include <iomanip>
int main(int argc,char**argv) {
 if(argc!=4 || (std::string(argv[3])!="request" && std::string(argv[3])!="response")) return 2;
 modsecurity::ModSecurity engine;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 modsecurity::RulesSet rules;
 int load=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<load<<" ERROR "<<rules.getParserError()<<"\n";
 if(load<0) return 3;
 std::ifstream input(argv[2]); if(!input) return 4;
 std::string line; std::vector<std::pair<std::string,std::string>> headers;
 std::string name;
 auto run=[&](){
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"CASE "<<name<<"\n";
  std::cout<<"CONNECTION "<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<" URI "<<tx.processURI("/fruit","GET","1.1")<<"\n";
  bool response=std::string(argv[3])=="response";
  for(const auto& h:headers) {std::cout<<"INPUT "<<std::quoted(h.first)<<" "<<std::quoted(h.second)<<"\n"; if(!response) tx.addRequestHeader(h.first,h.second);}
  std::cout<<"REQUEST "<<tx.processRequestHeaders()<<"\n";
  std::cout<<"REQUEST_BODY "<<tx.processRequestBody()<<"\n";
  if(response) for(const auto& h:headers)tx.addResponseHeader(h.first,h.second);
  std::cout<<"RESPONSE "<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
  std::cout<<"RESPONSE_BODY "<<tx.processResponseBody()<<" LOGGING "<<tx.processLogging()<<"\n";
  for(const auto& m:tx.m_rulesMessages)std::cout<<"LOG "<<m.m_rule.m_ruleId<<" MSG "<<std::quoted(m.m_message)<<" DATA "<<std::quoted(m.m_data)<<"\n";
 };
 while(std::getline(input,line)) {
  if(line.rfind("CASE\t",0)==0){if(!name.empty())run();name=line.substr(5);headers.clear();}
  else if(!line.empty()){auto p=line.find('\t');if(p==std::string::npos)return 5;headers.emplace_back(line.substr(0,p),line.substr(p+1));}
 }
 if(!name.empty())run();
}
