#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>
int main(int argc,char**argv){if(argc!=2)return 2;std::string root=argv[1],name;std::ifstream cases(root+"/cases.txt");modsecurity::ModSecurity engine;
std::cerr<<"RUNTIME\t"<<engine.whoAmI()<<"\n";
while(std::getline(cases,name)){std::cout<<"CASE\t"<<name<<"\n";modsecurity::RulesSet rules;
if(rules.loadFromUri((root+"/"+name+".conf").c_str())<0){std::cerr<<rules.getParserError();return 3;}std::cout<<"LOAD\tOK\n";
std::ifstream inputs(root+"/inputs.tsv");std::string line;int i=0;
while(std::getline(inputs,line)){auto pos=line.find('\t');auto method=line.substr(0,pos),uri=line.substr(pos+1);std::cout<<"TX\t"<<i++<<"\t"<<method<<"\t"<<uri<<"\n";
modsecurity::Transaction tx(&engine,&rules,nullptr);
std::cout<<"RETURN\tconnection\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
std::cout<<"RETURN\turi\t"<<tx.processURI(uri.c_str(),method.c_str(),"1.1")<<"\n";
std::cout<<"RETURN\trequest_headers\t"<<tx.processRequestHeaders()<<"\n";
std::cout<<"RETURN\trequest_body\t"<<tx.processRequestBody()<<"\n";
std::cout<<"RETURN\tresponse_headers\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
std::cout<<"RETURN\tresponse_body\t"<<tx.processResponseBody()<<"\n";
std::cout<<"RETURN\tlogging\t"<<tx.processLogging()<<"\n";
for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
}}
}
