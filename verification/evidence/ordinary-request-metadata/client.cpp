#include <modsecurity/modsecurity.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
std::string hex(const std::string &s) { const char *d="0123456789abcdef"; std::string o; for(unsigned char c:s){o+=d[c>>4];o+=d[c&15];} return o; }
int main(int argc,char **argv) {
 if(argc!=2) return 2;
 modsecurity::ModSecurity m; modsecurity::RulesSet r;
 std::ifstream f(argv[1]); std::string s((std::istreambuf_iterator<char>(f)),{});
 int loaded=r.load(s.c_str()); std::cout<<"load "<<loaded<<"\n"; if(loaded<0){std::cout<<r.getParserError()<<"\n";return 1;}
 int n=0;
 for(auto method:{"GET","POST","GET"}) {
  auto version=n==1?"1.0":"1.1"; auto uri=n==1?"/garden?flower=rose&color=red":"/garden?flower=iris&color=blue";
  modsecurity::Transaction t(&m,&r,nullptr); std::cout<<"case "<<n++<<"\n";
  std::cout<<"uri "<<t.processURI(uri,method,version)<<"\n";
  t.addRequestHeader("Content-Type","text/plain"); t.addRequestHeader("Content-Length",method==std::string("POST")?"4":"0"); t.addRequestHeader("X-Garden","rose");
  if(method==std::string("POST")) t.appendRequestBody((const unsigned char*)"rose",4);
  for(int phase:{1,2,5}) {
   int result=phase==1?t.processRequestHeaders():phase==2?t.processRequestBody():t.processLogging();
   std::cout<<"phase "<<phase<<" result "<<result<<"\n";
   for(const auto &msg:t.m_rulesMessages) std::cout<<msg.m_rule.m_ruleId<<" "<<hex(msg.m_message)<<" "<<hex(msg.m_data)<<"\n";
  }
 }
}
