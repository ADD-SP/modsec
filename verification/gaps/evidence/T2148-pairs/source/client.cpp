#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>
static std::string hx(const std::string& s) { const char* h="0123456789abcdef"; std::string o; for(unsigned char c:s){o+=h[c>>4];o+=h[c&15];}return o; }
int main(int argc,char**argv){
 if(argc!=3)return 2;
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 std::cout<<"VERSION\t"<<engine.whoAmI()<<"\n";
 int loaded=rules.loadFromUri(argv[1]); std::cout<<"LOAD\t"<<loaded<<"\n";
 if(loaded<0){std::cout<<"ERROR\t"<<hx(rules.getParserError())<<"\n";return 3;}
 std::ifstream in(argv[2]);std::string uri;int n=0;
 while(std::getline(in,uri)){
  modsecurity::Transaction tx(&engine,&rules,nullptr);std::cout<<"BEGIN\t"<<n++<<"\t"<<hx(uri)<<"\n";
  std::cout<<"STAGE\tconnection\t"<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\n";
  std::cout<<"STAGE\turi\t"<<tx.processURI(uri.c_str(),"GET","1.1")<<"\n";
  std::cout<<"STAGE\trequest_headers\t"<<tx.processRequestHeaders()<<"\n";
  std::cout<<"STAGE\trequest_body\t"<<tx.processRequestBody()<<"\n";
  std::cout<<"STAGE\tresponse_headers\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
  std::cout<<"STAGE\tresponse_body\t"<<tx.processResponseBody()<<"\n";
  std::cout<<"STAGE\tlogging\t"<<tx.processLogging()<<"\n";
  for(const auto& m:tx.m_rulesMessages)std::cout<<"MESSAGE\t"<<m.m_rule.m_ruleId<<"\t"<<m.getPhase()<<"\t"<<hx(m.m_message)<<"\t"<<hx(m.m_data)<<"\n";
  std::cout<<"END\n";
 }
}
