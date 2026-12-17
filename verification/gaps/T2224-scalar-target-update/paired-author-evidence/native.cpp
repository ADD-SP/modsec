#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc,char**argv){
 if(argc!=2)return 2;
 std::string root=argv[1]; modsecurity::ModSecurity engine;
 std::cerr<<"runtime="<<engine.whoAmI()<<"\n";
 std::ifstream configs(root+"/configs.txt");std::string config;
 while(std::getline(configs,config)){
  modsecurity::RulesSet rules;
  if(rules.loadFromUri((root+"/fixtures/"+config+".conf").c_str())<0){std::cout<<"LOAD\t"<<config<<"\trejected\t"<<rules.m_parserError.str()<<"\n";continue;}
  std::cout<<"LOAD\t"<<config<<"\taccepted\n";
  std::ifstream cases(root+"/cases.tsv");std::string row;
  while(std::getline(cases,row)){
   std::istringstream fields(row);std::string label,uri,body;
   std::getline(fields,label,'\t');std::getline(fields,uri,'\t');std::getline(fields,body);
   modsecurity::Transaction tx(&engine,&rules,nullptr);
   int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80),u=tx.processURI(uri.c_str(),"POST","1.1");
   tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");tx.addRequestHeader("Content-Length",std::to_string(body.size()));
   int p1=tx.processRequestHeaders();int a=tx.appendRequestBody((const unsigned char*)body.data(),body.size());int p2=tx.processRequestBody();
   tx.addResponseHeader("Content-Type","text/plain");tx.addResponseHeader("Content-Length","4");
   int p3=tx.processResponseHeaders(200,"HTTP/1.1");tx.appendResponseBody((const unsigned char*)"plum",4);int p4=tx.processResponseBody();int p5=tx.processLogging();
   std::cout<<"CASE\t"<<config<<"\t"<<label<<"\tconnection="<<c<<"\turi="<<u<<"\tp1="<<p1<<"\tattach="<<a<<"\tp2="<<p2<<"\tp3="<<p3<<"\tp4="<<p4<<"\tp5="<<p5<<"\tcount="<<tx.m_rulesMessages.size()<<"\n";
   for(const auto&m:tx.m_rulesMessages){
    std::cout<<"MESSAGE\t"<<config<<"\t"<<label<<"\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\t"<<m.m_rule.m_ver<<"\t"<<m.m_rule.m_rev<<"\t";
    bool first=true;for(const auto&t:m.m_tags){if(!first)std::cout<<",";std::cout<<t;first=false;}std::cout<<"\n";
   }
  }
 }
}
