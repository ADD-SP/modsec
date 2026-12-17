#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
std::string hex(const std::string &s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setfill('0')<<std::setw(2)<<(int)c;return o.str();}
int main(int argc,char**argv){
 if(argc!=3)return 2;
 modsecurity::ModSecurity ms;std::cerr<<"VERSION "<<ms.whoAmI()<<"\n";
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);std::cerr<<"LOAD "<<loaded<<" "<<rules.getParserError()<<"\n";if(loaded<0)return 3;
 std::ifstream in(argv[2]);std::string line;int i=0;
 while(std::getline(in,line)){
  auto sep=line.find('\t');if(sep==std::string::npos)return 4;
  auto sep2=line.find('\t',sep+1);if(sep2==std::string::npos)return 4;
  auto method=line.substr(0,sep),uri=line.substr(sep+1,sep2-sep-1),body=line.substr(sep2+1);
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  std::cerr<<"TX "<<i<<" connection "<<tx.processConnection("127.0.0.1",4242,"127.0.0.1",8080)<<"\n";
  std::cerr<<"TX "<<i<<" uri "<<tx.processURI(uri.c_str(),method.c_str(),"1.1")<<"\n";
  tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
  tx.appendRequestBody((const unsigned char*)body.data(),body.size());
  for(int p=1;p<=5;p++){
   int ret=p==1?tx.processRequestHeaders():p==2?tx.processRequestBody():p==3?tx.processResponseHeaders(200,"HTTP/1.1"):p==4?tx.processResponseBody():tx.processLogging();
   std::cerr<<"TX "<<i<<" phase "<<p<<" return "<<ret<<"\n";
   std::cout<<"SNAP\t"<<i<<"\t"<<p<<"\n";
   for(auto &m:tx.m_rulesMessages){
    std::cout<<"M\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
    std::cerr<<"TX "<<i<<" phase "<<p<<" rule "<<m.m_rule.m_ruleId<<" message "<<hex(m.m_message)<<" data "<<hex(m.m_data)<<" match "<<hex(m.m_match)<<"\n";
   }
  }
  ++i;
 }
}
