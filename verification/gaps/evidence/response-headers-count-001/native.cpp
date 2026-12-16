#include <modsecurity/modsecurity.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/variable_value.h>
#include <fstream>
#include <sstream>
#include <iostream>
std::string read(const char* f){std::ifstream s(f);return {std::istreambuf_iterator<char>(s),{}};}
std::string hex(const std::string &s){const char *h="0123456789abcdef";std::string out;for(unsigned char c:s){out+=h[c>>4];out+=h[c&15];}return out;}
void dump(modsecurity::Transaction &t,const std::string &stage){
 std::vector<const modsecurity::VariableValue*> v; t.m_variableResponseHeaders.resolve(&v);
 std::cout<<"HOST "<<stage<<" entries="<<v.size();
 for(auto x:v){std::cout<<" ["<<x->getKey()<<"="<<x->getValue()<<"]";delete x;}
 std::cout<<"\n";
 std::vector<const modsecurity::VariableValue*> entries;t.m_variableResponseHeaders.resolve(&entries);
 for(auto x:entries){std::cout<<"ENTRY "<<stage<<" "<<hex(x->getKey())<<" "<<hex(x->getValue())<<"\n";delete x;}
}
int main(){
 modsecurity::ModSecurity engine; std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 modsecurity::RulesSet scalar; std::cout<<"SCALAR_LOAD "<<scalar.load(read("scalar.conf").c_str())<<" "<<scalar.getParserError()<<"\n";
 modsecurity::RulesSet rules; auto loaded=rules.load(read("rules.conf").c_str());
 std::cout<<"LOAD "<<loaded<<" "<<rules.getParserError()<<"\n"; if(loaded<0)return 2;
 std::istringstream cases(read("inputs.tsv")); std::string c;
 while(std::getline(cases,c)){
  std::cout<<"CASE "<<c<<"\n";modsecurity::Transaction t(&engine,&rules,nullptr);
  dump(t,"new");
  std::cout<<"URI "<<t.processURI("/fruit","GET","1.1")<<"\n";
  std::cout<<"P1 "<<t.processRequestHeaders()<<"\n";
  std::cout<<"P2 "<<t.processRequestBody()<<"\n";
  std::istringstream hs(read("headers.tsv"));std::string row;
  while(std::getline(hs,row)){auto a=row.find('\t'),b=row.find('\t',a+1);if(row.substr(0,a)==c)t.addResponseHeader(row.substr(a+1,b-a-1),row.substr(b+1));}
  dump(t,"attached");
  std::cout<<"P3 "<<t.processResponseHeaders(200,"HTTP/1.1")<<"\n";dump(t,"p3");
  std::cout<<"P4 "<<t.processResponseBody()<<"\n";dump(t,"p4");
  std::cout<<"P5 "<<t.processLogging()<<"\n";dump(t,"p5");
  for(const auto &m:t.m_rulesMessages)std::cout<<"MESSAGE "<<m.m_message<<"\n";
 }
}
