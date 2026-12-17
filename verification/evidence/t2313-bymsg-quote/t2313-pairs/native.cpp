#include <fstream>
#include <iostream>
#include <sstream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
std::string hex(const std::string&s){const char*d="0123456789abcdef";std::string out;for(unsigned char c:s){out+=d[c>>4];out+=d[c&15];}return out;}
int main(int argc,char**argv){
 if(argc!=3)return 2;
 modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD\t"<<(loaded<0?"rejected":"accepted")<<"\n";
 if(loaded<0){std::cout<<"ERROR\t"<<rules.getParserError()<<"\n";return 0;}
 std::ifstream in(argv[2]);std::string row;
 while(std::getline(in,row)){auto pos=row.find('\t');auto name=row.substr(0,pos),uri=row.substr(pos+1);
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 int u=tx.processURI(uri.c_str(),"GET","1.1");
 std::cout<<"PREPARE\t"<<name<<"\t"<<u<<"\n";
 for(int phase=1;phase<=2;phase++){
 int r=phase==1?tx.processRequestHeaders():tx.processRequestBody();
 std::cout<<"RETURN\t"<<name<<"\t"<<phase<<"\t"<<r<<"\n";
 for(const auto&m:tx.m_rulesMessages){std::cout<<"MESSAGE\t"<<name<<"\t"<<phase<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\t";bool first=true;for(const auto&t:m.m_tags){if(!first)std::cout<<",";first=false;std::cout<<hex(t);}std::cout<<"\n";}
 std::cout<<"END\t"<<name<<"\t"<<phase<<"\n";
 }
 }
}
