#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::string unhex(const std::string &s){std::string r;for(size_t i=0;i<s.size();i+=2)r.push_back(std::stoi(s.substr(i,2),nullptr,16));return r;}
std::string hex(const std::string &s){static const char *h="0123456789abcdef";std::string r;for(unsigned char c:s){r+=h[c>>4];r+=h[c&15];}return r;}
int main(int argc,char **argv){
 modsecurity::ModSecurity engine; std::cerr<<engine.whoAmI()<<"\n"; modsecurity::RulesSet rules;
 int n=rules.loadFromUri(argv[1]);std::cout<<"LOAD\t"<<n<<"\n";if(n<0){std::cerr<<rules.getParserError();return 1;}
 std::ifstream in(argv[2]);std::string line;
 while(std::getline(in,line)){
  std::vector<std::string> f;std::stringstream ss(line);std::string s;while(std::getline(ss,s,'\t'))f.push_back(s);
  const auto &label=f.at(0);auto body=unhex(f.at(1));modsecurity::Transaction tx(&engine,&rules,nullptr);
  tx.processURI("/palette","GET","1.1");tx.addRequestHeader("Host","local.invalid");
  int p1=tx.processRequestHeaders(),p2=tx.processRequestBody();
  for(size_t i=2;i<f.size();++i){auto sep=f[i].find('=');auto k=unhex(f[i].substr(0,sep)),v=unhex(f[i].substr(sep+1));tx.addResponseHeader(k,v);}
  int p3=tx.processResponseHeaders(200,"HTTP/1.1");int append=tx.appendResponseBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
  std::cout<<"RETURN\t"<<label<<"\t"<<p1<<"\t"<<p2<<"\t"<<p3<<"\tappend="<<append<<"\n";
  std::cout<<"RETAIN\t"<<label<<"\tappend\t"<<hex(std::string(tx.getResponseBody(),tx.getResponseBodyLength()))<<"\n";
  int p4=tx.processResponseBody();std::cout<<"RETAIN\t"<<label<<"\tp4\t"<<hex(std::string(tx.getResponseBody(),tx.getResponseBodyLength()))<<"\n";
  int p5=tx.processLogging();std::cout<<"FINAL\t"<<label<<"\t"<<p4<<"\t"<<p5<<"\n";
  for(const auto &m:tx.m_rulesMessages){std::cout<<"MSG\t"<<label<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";}
 }
}
