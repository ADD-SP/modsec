#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
std::string hex(const std::string&s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setfill('0')<<std::setw(2)<<unsigned(c);return o.str();}
void quiet(void*,const void*){}
int main(int argc,char**argv){
 if(argc!=2)return 2;
 modsecurity::ModSecurity engine;engine.setServerLogCb(quiet);
 std::cerr<<engine.whoAmI()<<"\n";
 std::ifstream list(argv[1]);std::string d;
 while(std::getline(list,d))for(auto mode:{"direct","include"}){
 std::cout<<"CASE\t"<<d<<"\t"<<mode<<"\n";
 modsecurity::RulesSet rules;int n=rules.loadFromUri((d+(std::string(mode)=="direct"?"/pear.conf":"/apple.conf")).c_str());
 std::cout<<"LOAD\t"<<n<<"\n";if(n<0){std::cout<<"ERROR\t"<<hex(rules.getParserError())<<"\n";continue;}
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 std::cout<<"URI_RETURN\t"<<tx.processURI("/fruit","GET","1.1")<<"\n";
 std::cout<<"HEADERS_RETURN\t"<<tx.processRequestHeaders()<<"\n";
 std::cout<<"COUNT\t"<<tx.m_rulesMessages.size()<<"\n";
 int j=0;for(const auto&m:tx.m_rulesMessages){std::cout<<"MSG\t"<<j<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";int k=0;for(const auto&t:m.m_tags)std::cout<<"TAG\t"<<j<<"\t"<<k++<<"\t"<<hex(t)<<"\n";++j;}
 }
}
