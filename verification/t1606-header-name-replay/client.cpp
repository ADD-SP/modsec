#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
#include <vector>
using H=std::vector<std::pair<std::string,std::string>>;
H parse(const std::string&s){H h;if(s=="-")return h;std::istringstream in(s);std::string x;while(std::getline(in,x,';')){auto pos=x.find('=');h.emplace_back(x.substr(0,pos),x.substr(pos+1));}return h;}
int main(int argc,char**argv){if(argc!=3)return 2;modsecurity::ModSecurity engine;std::cout<<"VERSION "<<engine.whoAmI()<<"\n";modsecurity::RulesSet rules;int load=rules.loadFromUri(argv[1]);std::cout<<"LOAD "<<load<<" ERROR "<<rules.getParserError()<<"\n";if(load<0)return 3;std::ifstream in(argv[2]);std::string l;
while(std::getline(in,l)){std::istringstream line(l);std::string n,r,s;std::getline(line,n,'\t');std::getline(line,r,'\t');std::getline(line,s,'\t');auto req=parse(r),res=parse(s);std::cout<<"CASE "<<n<<"\nINPUT "<<r<<" "<<s<<"\n";modsecurity::Transaction tx(&engine,&rules,nullptr);std::cout<<"CONNECTION "<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<" URI "<<tx.processURI("/orchard-probe","GET","1.1")<<"\n";for(auto&h:req)tx.addRequestHeader(h.first,h.second);std::cout<<"P1 "<<tx.processRequestHeaders()<<"\nP2 "<<tx.processRequestBody()<<"\n";for(auto&h:res)tx.addResponseHeader(h.first,h.second);std::cout<<"P3 "<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\nP4 "<<tx.processResponseBody()<<"\nP5 "<<tx.processLogging()<<"\n";
for(auto&m:tx.m_rulesMessages)std::cout<<"LOG "<<m.m_rule.m_ruleId<<" MSG "<<std::quoted(m.m_message)<<" DATA "<<std::quoted(m.m_data)<<"\n";
for(auto k:{"hits","trace","label","val"}){auto v=tx.m_collections.m_tx_collection->resolveFirst(k);std::cout<<"TX "<<k<<" "<<(v?*v:"<absent>")<<"\n";}}
}

