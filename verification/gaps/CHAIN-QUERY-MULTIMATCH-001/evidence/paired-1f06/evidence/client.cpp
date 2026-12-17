#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
std::string hex(const std::string &s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setw(2)<<std::setfill('0')<<(int)c;return o.str();}
int main(int argc,char **argv){
 if(argc!=3)return 2;
 modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 std::cerr<<engine.whoAmI()<<"\n";
 if(rules.loadFromUri(argv[1])<0){std::cerr<<rules.getParserError();return 3;}
 std::cout<<"LOAD\taccepted\n";
 std::ifstream inputs(argv[2]);std::string uri;int i=0;
 while(std::getline(inputs,uri)){
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 std::cout<<"TX\t"<<i++<<"\t"<<hex(uri)<<"\n";
 std::cout<<"STAGE\tconnection\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
 std::cout<<"URI_RETURN\t"<<tx.processURI(uri.c_str(),"GET","1.1")<<"\n";
 std::cout<<"STAGE\trequest_headers\t"<<tx.processRequestHeaders()<<"\n";
 std::cout<<"STAGE\trequest_body\t"<<tx.processRequestBody()<<"\n";
 std::cout<<"STAGE\tresponse_headers\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
 std::cout<<"STAGE\tresponse_body\t"<<tx.processResponseBody()<<"\n";
 std::cout<<"STAGE\tlogging\t"<<tx.processLogging()<<"\n";
 for(const auto &m:tx.m_rulesMessages)std::cout<<"MSG\t"<<m.m_rule.m_ruleId<<"\t"<<m.getPhase()<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
 }
}
