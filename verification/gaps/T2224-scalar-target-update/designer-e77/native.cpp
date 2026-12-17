#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
std::string hex(const std::string&s){const char*d="0123456789abcdef";std::string r;for(unsigned char c:s){r+=d[c>>4];r+=d[c&15];}return r;}
int main(int argc,char**argv){modsecurity::ModSecurity m;if(argc==2 && std::string(argv[1])=="--version"){std::cout<<m.whoAmI()<<"\n";return 0;}if(argc!=3)return 2;modsecurity::RulesSet r;std::ifstream f(argv[1]);std::stringstream text;text<<f.rdbuf();int load=r.load(text.str().c_str());if(load<0){std::cout<<"LOAD\treject\t"<<hex(r.getParserError())<<"\n";return 0;}std::cout<<"LOAD\taccept\n";std::ifstream inputs(argv[2]);std::string line;while(std::getline(inputs,line)){auto tab=line.find('\t');auto id=line.substr(0,tab),uri=line.substr(tab+1);modsecurity::Transaction tx(&m,&r,nullptr);int u=tx.processURI(uri.c_str(),"POST","1.1");int p1=tx.processRequestHeaders();int p2=tx.processRequestBody();std::cout<<"PHASE\t"<<id<<"\t"<<u<<"\t"<<p1<<"\t"<<p2<<"\n";for(const auto&msg:tx.m_rulesMessages){std::string tags;for(const auto&t:msg.m_tags){if(!tags.empty())tags+='|';tags+=t;}std::cout<<"MSG\t"<<id<<"\t"<<msg.m_rule.m_ruleId<<"\t"<<hex(msg.m_message)<<"\t"<<hex(msg.m_data)<<"\t"<<hex(tags)<<"\t"<<hex(msg.m_rule.m_ver)<<"\t"<<hex(msg.m_rule.m_rev)<<"\n";}}}
