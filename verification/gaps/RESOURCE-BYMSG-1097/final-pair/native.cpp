#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::vector<std::string> split(std::string s){std::vector<std::string> a; std::stringstream f(s); while(std::getline(f,s,'\t'))a.push_back(s);return a;}
int main(int argc,char**argv){if(argc!=3)return 2; modsecurity::ModSecurity engine; std::cout<<"VERSION\t"<<engine.whoAmI()<<"\n";modsecurity::RulesSet rules;std::ifstream r(argv[1]);std::string source((std::istreambuf_iterator<char>(r)),{});int loaded=rules.load(source.c_str());std::cout<<"LOAD\t"<<(loaded>=0?"accepted":"rejected")<<"\n";if(loaded<0){std::cout<<rules.getParserError()<<"\n";return 0;}std::ifstream in(argv[2]);std::string line;while(std::getline(in,line)){auto a=split(line);modsecurity::Transaction tx(&engine,&rules,nullptr);auto c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);auto u=tx.processURI("/orchard",a[1].c_str(),"1.1");const char* names[]={"X-Fruit","X-Seed","X-Basket"};for(int i=0;i<3;i++)if(a[i+2]!="-")tx.addRequestHeader(names[i],a[i+2]);auto h=tx.processRequestHeaders();auto b=tx.processRequestBody();std::cout<<"PHASE\t"<<a[0]<<"\t"<<c<<","<<u<<","<<h<<","<<b<<"\n";for(auto &m:tx.m_rulesMessages)std::cout<<"MSG\t"<<a[0]<<"\t"<<m.m_rule.m_ruleId<<"\t"<<m.getPhase()<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";}}
