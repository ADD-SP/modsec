#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::vector<std::string> split(std::string s,char d){std::vector<std::string>v;std::stringstream f(s);std::string x;while(std::getline(f,x,d))v.push_back(x);return v;}
int main(int argc,char**argv){if(argc!=2)return 2;std::string root=argv[1];std::ifstream cases(root+"/cases.txt");std::string c;while(std::getline(cases,c)){
 modsecurity::ModSecurity engine;std::cout<<"VERSION\t"<<engine.whoAmI()<<"\n";std::cout<<"CASE\t"<<c<<"\n";modsecurity::RulesSet rules;auto loaded=rules.loadFromUri((root+"/"+c+".conf").c_str());std::cout<<"LOAD\t"<<(loaded>=0?"OK":"ERROR")<<"\t"<<loaded<<"\n";if(loaded<0){std::cout<<rules.getParserError();continue;}
 std::ifstream inputs(root+"/inputs.tsv");std::string line;while(std::getline(inputs,line)){auto f=split(line,'\t');std::cout<<"TX\t"<<f[0]<<"\n";modsecurity::Transaction tx(&engine,&rules,nullptr);
 std::cout<<"RETURN\tconnection\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
 std::cout<<"RETURN\turi\t"<<tx.processURI("/orchard/check",f[1].c_str(),"HTTP/1.1")<<"\n";
 if(f[2]!="-")for(auto h:split(f[2],'|')){auto i=h.find('=');auto n=h.substr(0,i),v=h.substr(i+1);std::cout<<"HEADER_RETURN\t"<<tx.addRequestHeader((const unsigned char*)n.data(),n.size(),(const unsigned char*)v.data(),v.size())<<"\n";}
 std::cout<<"RETURN\theaders\t"<<tx.processRequestHeaders()<<"\n";
 std::cout<<"RETURN\tbody\t"<<tx.processRequestBody()<<"\n";
 for(auto const&m:tx.m_rulesMessages)std::cout<<"MSG\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
 }} }
