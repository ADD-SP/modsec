#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
struct Header { std::string side,name,value; };
struct Case { std::string name; std::vector<Header> headers; };
int main(int argc,char **argv) {
 if(argc!=3) {std::cerr << "usage: native rules.conf cases.tsv\n";return 2;}
 modsecurity::ModSecurity ms;
 std::cout << "VERSION\t" << ms.whoAmI() << "\n";
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout << "LOAD\t" << loaded << "\n";
 if(loaded<0) {std::cerr << rules.getParserError();return 3;}
 std::ifstream in(argv[2]); if(!in)return 4;
 std::vector<Case> cases; std::string line;
 while(std::getline(in,line)) {
  auto a=line.find('\t'),b=line.find('\t',a+1),c=line.find('\t',b+1);
  if(a==std::string::npos||b==std::string::npos||c==std::string::npos)return 5;
  auto label=line.substr(0,a),side=line.substr(a+1,b-a-1);
  if(side=="BEGIN")cases.push_back({label,{}});
  else {if(cases.empty()||cases.back().name!=label)return 6;cases.back().headers.push_back({side,line.substr(b+1,c-b-1),line.substr(c+1)});}
 }
 for(const auto &test:cases) {
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  std::cout<<"CASE\t"<<test.name<<"\n";
  std::cout<<"connection\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
  std::cout<<"uri\t"<<tx.processURI("/fruit","GET","1.1")<<"\n";
  for(const auto &h:test.headers)if(h.side=="request") std::cout<<"add_request\t"<<tx.addRequestHeader(h.name,h.value)<<"\n";
  std::cout<<"request_headers\t"<<tx.processRequestHeaders()<<"\n";
  std::cout<<"request_body\t"<<tx.processRequestBody()<<"\n";
  for(const auto &h:test.headers)if(h.side=="response")std::cout<<"add_response\t"<<tx.addResponseHeader(h.name,h.value)<<"\n";
  std::cout<<"response_headers\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
  std::cout<<"response_body\t"<<tx.processResponseBody()<<"\n";
  std::cout<<"logging\t"<<tx.processLogging()<<"\n";
  for(const auto &m:tx.m_rulesMessages) std::cout<<"MESSAGE\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
 }
}
