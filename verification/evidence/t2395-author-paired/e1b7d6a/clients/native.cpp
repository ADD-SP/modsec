#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iterator>
std::string read(const std::string&p){std::ifstream f(p,std::ios::binary);return std::string(std::istreambuf_iterator<char>(f),{});}
int main(int argc,char**argv){if(argc!=2)return 2; std::string root=argv[1]; modsecurity::ModSecurity ms; std::cout<<"version "<<ms.whoAmI()<<"\n";std::ifstream cases(root+"/inputs/cases.tsv");std::string line;while(std::getline(cases,line)){std::istringstream row(line);std::string name,path,body;std::getline(row,name,'\t');std::getline(row,path,'\t');std::getline(row,body);modsecurity::RulesSet rules;int load=rules.loadFromUri(path.c_str());std::cout<<name<<" load "<<load<<"\n";if(load<0){std::cout<<rules.getParserError()<<"\n";return 3;}for(int i=0;i<(name=="both"?2:1);i++){std::string id=name+"-"+std::to_string(i);modsecurity::Transaction tx(&ms,&rules,id.c_str(),nullptr);std::cout<<id<<" connection "<<tx.processConnection("192.0.2.1",1234,"192.0.2.2",80)<<"\n";std::cout<<id<<" uri "<<tx.processURI("/fruit","POST","1.1")<<"\n";tx.addRequestHeader("Content-Type","text/plain");std::cout<<id<<" phase1 "<<tx.processRequestHeaders()<<"\n";if(body!="absent"){auto b=read(root+"/inputs/"+((body=="empty"||i==1)?"empty.txt":"request.txt"));std::cout<<id<<" appendC "<<tx.appendRequestBody(reinterpret_cast<const unsigned char*>(b.data()),b.size())<<"\n";}std::cout<<id<<" phase2 "<<tx.processRequestBody()<<"\n";tx.addResponseHeader("Content-Type","text/plain");std::cout<<id<<" phase3 "<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";if(body!="absent"){auto b=read(root+"/inputs/"+((body=="empty"||i==1)?"empty.txt":"response.txt"));std::cout<<id<<" appendE "<<tx.appendResponseBody(reinterpret_cast<const unsigned char*>(b.data()),b.size())<<"\n";}std::cout<<id<<" phase4 "<<tx.processResponseBody()<<"\n";std::cout<<id<<" logging "<<tx.processLogging()<<"\n";for(const auto&m:tx.m_rulesMessages)std::cout<<id<<" message "<<m.m_rule.m_ruleId<<" "<<m.m_message<<"\n";}}}
