#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
std::vector<std::string> split(const std::string&s,char c){std::vector<std::string>v;std::istringstream in(s);std::string x;while(std::getline(in,x,c))v.push_back(x);return v;}
int main(int argc,char**argv){if(argc!=3)return 2;modsecurity::ModSecurity engine;modsecurity::RulesSet rules;std::cout<<"version="<<engine.whoAmI()<<"\n";int loaded=rules.loadFromUri(argv[1]);std::cout<<"load="<<loaded<<"\n";if(loaded<0){std::cerr<<rules.m_parserError.str();return 2;}
std::ifstream in(argv[2]);std::string line;while(std::getline(in,line)){auto f=split(line,'\t');modsecurity::Transaction tx(&engine,&rules,nullptr);std::cout<<"case="<<f[0]<<"\n";
std::cout<<"connection="<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\n";std::cout<<"uri="<<tx.processURI("/orchard-probe","GET","1.1")<<"\n";
for(auto &h:split(f[1],';')){auto n=h.find('=');tx.addRequestHeader(h.substr(0,n),h.substr(n+1));}
std::cout<<"p1="<<tx.processRequestHeaders()<<"\n";std::cout<<"p2="<<tx.processRequestBody()<<"\n";
for(auto &h:split(f[2],';')){auto n=h.find('=');tx.addResponseHeader(h.substr(0,n),h.substr(n+1));}
std::cout<<"p3="<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";std::cout<<"p4="<<tx.processResponseBody()<<"\n";std::cout<<"p5="<<tx.processLogging()<<"\n";
for(const auto&m:tx.m_rulesMessages)std::cout<<"message="<<m.m_rule.m_ruleId<<":"<<m.m_message<<" data="<<m.m_data<<"\n";
}}
