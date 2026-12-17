#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
void dump(const std::string &id,int p,modsecurity::Transaction &tx){int i=0;for(const auto &m:tx.m_rulesMessages)std::cout<<"MSG\t"<<id<<'\t'<<p<<'\t'<<i++<<'\t'<<m.m_rule.m_ruleId<<'\t'<<m.m_message<<'\t'<<m.m_data<<'\n';}
int main(int argc,char**argv){if(argc!=3)return 2;modsecurity::ModSecurity engine;std::cerr<<engine.whoAmI()<<'\n';modsecurity::RulesSet rules;int n=rules.loadFromUri(argv[1]);if(n<0){std::cout<<"LOAD\tERR\t"<<rules.getParserError()<<'\n';return 0;}std::cout<<"LOAD\tOK\nNATIVE_COUNT\t"<<n<<'\n';std::ifstream in(argv[2]);std::string line;while(std::getline(in,line)){std::istringstream row(line);std::string id,method,uri;std::getline(row,id,'\t');std::getline(row,method,'\t');std::getline(row,uri,'\t');modsecurity::Transaction tx(&engine,&rules,nullptr);int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);int u=tx.processURI(uri.c_str(),method.c_str(),"1.1");std::cout<<"SETUP\t"<<id<<'\t'<<c<<'\t'<<u<<'\n';int r=tx.processRequestHeaders();std::cout<<"RETURN\t"<<id<<"\t1\t"<<r<<'\n';dump(id,1,tx);r=tx.processRequestBody();std::cout<<"RETURN\t"<<id<<"\t2\t"<<r<<'\n';dump(id,2,tx);}}
