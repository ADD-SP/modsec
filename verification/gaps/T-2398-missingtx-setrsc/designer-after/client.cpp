#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
int main(int argc,char**argv){
 if(argc!=2)return 2;std::string root=argv[1];

 std::ifstream configs(root+"/configs.txt");std::string name;while(std::getline(configs,name)){
 modsecurity::ModSecurity ms;std::cerr<<ms.whoAmI()<<"\n";
 modsecurity::RulesSet rules;int load=rules.loadFromUri((root+"/"+name+".conf").c_str());
 if(load<0){std::cout<<"LOAD\t"<<name<<"\trejected\n";std::cerr<<name<<": "<<rules.getParserError()<<"\n";continue;}std::cout<<"LOAD\t"<<name<<"\taccepted\n";
 std::ifstream in(root+"/cases.tsv");std::string line;
 while(std::getline(in,line)){std::istringstream row(line);std::string c,method,uri;std::getline(row,c,'\t');std::getline(row,method,'\t');std::getline(row,uri,'\t');
 modsecurity::Transaction tx(&ms,&rules,nullptr);
 std::cout<<"SETUP\t"<<name<<"\t"<<c<<"\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\t"<<tx.processURI(uri.c_str(),method.c_str(),"1.1")<<"\n";
 tx.addRequestHeader("Host","fruit.invalid");tx.addRequestHeader("Content-Length","0");
 std::cout<<"PHASE\t"<<name<<"\t"<<c<<"\t1\t"<<tx.processRequestHeaders()<<"\n";
 std::cout<<"PHASE\t"<<name<<"\t"<<c<<"\t2\t"<<tx.processRequestBody()<<"\n";
 tx.addResponseHeader("Content-Type","text/plain");tx.addResponseHeader("Content-Length","5");
 std::cout<<"PHASE\t"<<name<<"\t"<<c<<"\t3\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
 tx.appendResponseBody((const unsigned char*)"fruit",5);
 std::cout<<"PHASE\t"<<name<<"\t"<<c<<"\t4\t"<<tx.processResponseBody()<<"\n";
 std::cout<<"PHASE\t"<<name<<"\t"<<c<<"\t5\t"<<tx.processLogging()<<"\n";
 for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG\t"<<name<<"\t"<<c<<"\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
 }
 }
}
