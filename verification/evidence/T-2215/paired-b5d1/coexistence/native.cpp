#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::string hex(const std::string &s) { const char *h="0123456789abcdef"; std::string o; for(unsigned char b:s){o+=h[b>>4];o+=h[b&15];} return o; }
int main(int argc,char **argv){
 if(argc!=2)return 2; std::string root=argv[1],c; std::ifstream cases(root+"/cases.txt");
 while(std::getline(cases,c)){
  modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
  std::cerr<<"runtime "<<engine.whoAmI()<<"\n";
  int load=rules.loadFromUri((root+"/rules/"+c+".conf").c_str());
  if(load<0){std::cout<<c<<"|-|load|error|"<<rules.getParserError()<<"\n";continue;}
  std::cout<<c<<"|-|load|ok\n";
  std::ifstream inputs(root+"/inputs.tsv"); std::string line;
  while(std::getline(inputs,line)){
   std::istringstream ss(line); std::string name,method,uri,hname,hvalue; std::getline(ss,name,'\t');std::getline(ss,method,'\t');std::getline(ss,uri,'\t');std::getline(ss,hname,'\t');std::getline(ss,hvalue,'\t');
   std::cerr<<"BEGIN "<<c<<" "<<name<<"\n"; modsecurity::Transaction tx(&engine,&rules,nullptr); size_t seen=0;
   int rc=0;
   for(int stage=0;stage<6;stage++){
    switch(stage){case 0:rc=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80); std::cout<<c<<"|"<<name<<"|connection|return|"<<rc<<"\n"; rc=tx.processURI(uri.c_str(),method.c_str(),"1.1"); std::cout<<c<<"|"<<name<<"|uri|return|"<<rc<<"\n"; tx.addRequestHeader(hname,hvalue);break;case 1:rc=tx.processRequestHeaders();break;case 2:rc=tx.processRequestBody();break;case 3:rc=tx.processResponseHeaders(200,"HTTP/1.1");break;case 4:rc=tx.processResponseBody();break;default:rc=tx.processLogging();}
    std::cout<<c<<"|"<<name<<"|"<<stage<<"|return|"<<rc<<"\n";
    size_t i=0;for(const auto &m:tx.m_rulesMessages){if(i++<seen)continue;std::cout<<c<<"|"<<name<<"|"<<stage<<"|message|"<<m.m_rule.m_ruleId<<"|"<<hex(m.m_message)<<"|"<<hex(m.m_data)<<"\n";}seen=tx.m_rulesMessages.size();
   }
   std::cerr<<"END "<<c<<" "<<name<<"\n";
  }
 }
}
