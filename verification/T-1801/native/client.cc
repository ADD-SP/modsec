#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>
int main(int argc,char **argv) {
 if(argc!=2) return 2;
 std::string root=argv[1],last;
 std::unique_ptr<modsecurity::ModSecurity> ms;
 std::unique_ptr<modsecurity::RulesSet> rs;
 std::ifstream input(root+"/inputs.tsv"); if(!input) return 3;
 std::string line; std::getline(input,line);
 while(std::getline(input,line)) {
  std::istringstream ss(line); std::vector<std::string> v; std::string s;
  while(std::getline(ss,s,'\t')) v.push_back(s);
  if(v.size()!=6) return 4;
  if(v[0]!=last) {
   rs.reset(); ms.reset(new modsecurity::ModSecurity()); rs.reset(new modsecurity::RulesSet());
   std::cout<<"VERSION\t"<<ms->whoAmI()<<"\n";
   int r=rs->loadFromUri((root+"/fixtures/"+v[0]+".conf").c_str());
   std::cout<<"LOAD\t"<<v[0]<<"\t"<<r<<"\t"<<rs->m_parserError.str()<<"\n";
   if(r<0) return 5;
   last=v[0];
  }
  std::string txid="fruit-"+v[0]+"-"+v[1];
  modsecurity::Transaction tx(ms.get(),rs.get(),txid.c_str(),nullptr);
  int c=tx.processConnection("127.0.0.1",12000,"127.0.0.1",8080);
  std::string uri="/fruit/"+v[0]+"/"+v[1];
  int u=tx.processURI(uri.c_str(),"GET","1.1");
  tx.addRequestHeader("Host","fruit.invalid"); tx.addRequestHeader("X-Mode",v[2]);
  if(v[3]!="-") tx.addRequestHeader("X-Bucket",v[3]=="empty"?"":v[3]);
  if(v[4]!="-") {tx.addRequestHeader("X-Write",v[4]); if(v[2]=="control") tx.addRequestHeader("X-Mark",v[3]);}
  if(v[5]!="-") tx.addRequestHeader("X-Delete",v[5]);
  int h=tx.processRequestHeaders();
  std::cout<<"TX\t"<<v[0]<<"\t"<<v[1]<<"\t"<<c<<","<<u<<","<<h<<"\n";
  for(auto const& msg:tx.m_rulesMessages) std::cout<<"MSG\t"<<v[0]<<"\t"<<v[1]<<"\t"<<msg.m_rule.m_ruleId<<"\t"<<msg.m_message<<"\t"<<msg.m_data<<"\n";
 }
}
