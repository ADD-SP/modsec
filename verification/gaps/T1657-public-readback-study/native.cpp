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
std::string unhex(const std::string&s){std::string v;for(size_t i=0;i<s.size();i+=2)v.push_back(static_cast<char>(std::stoi(s.substr(i,2),nullptr,16)));return v;}
std::string hex(const std::string&s){const char*d="0123456789abcdef";std::string v;for(unsigned char c:s){v+=d[c>>4];v+=d[c&15];}return v;}
int main(int argc,char**argv){if(argc!=3)return 2;modsecurity::ModSecurity engine;modsecurity::RulesSet rules;std::cout<<"version="<<engine.whoAmI()<<"\n";int loaded=rules.loadFromUri(argv[1]);std::cout<<"load="<<loaded<<"\n";if(loaded<0){std::cerr<<rules.m_parserError.str();return 2;}
std::ifstream in(argv[2]);std::string line;while(std::getline(in,line)){auto f=split(line,'\t');std::vector<std::pair<std::string,std::string>> headers;if(f[2]!="-")for(auto &h:split(f[2],',')){auto n=h.find(':');headers.emplace_back(unhex(h.substr(0,n)),unhex(h.substr(n+1)));}
modsecurity::Transaction tx(&engine,&rules,nullptr);std::cout<<"case="<<f[0]<<"\n";
std::cout<<"connection="<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\nuri="<<tx.processURI("/fruit","GET","1.1")<<"\n";
auto attach=[&](){for(auto &h:headers)std::cout<<"add="<<tx.addResponseHeader(h.first,h.second)<<"\n";};
if(f[1]=="early")attach();std::cout<<"p1="<<tx.processRequestHeaders()<<"\np2="<<tx.processRequestBody()<<"\n";
if(f[1]=="late")attach();std::cout<<"p3="<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\np4="<<tx.processResponseBody()<<"\np5="<<tx.processLogging()<<"\n";
for(const auto&m:tx.m_rulesMessages)std::cout<<"message="<<m.m_rule.m_ruleId<<" msg="<<hex(m.m_message)<<" data="<<hex(m.m_data)<<"\n";
}}
