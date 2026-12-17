#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::vector<std::string> split(const std::string&s,char c){std::vector<std::string>v;std::stringstream in(s);std::string t;while(std::getline(in,t,c))v.push_back(t);return v;}
int main(int argc,char**argv){if(argc!=4)return 2;modsecurity::ModSecurity engine;modsecurity::RulesSet rules;std::cerr<<engine.whoAmI()<<"\n";int n=rules.loadFromUri(argv[1]);std::cout<<"LOAD|"<<n<<"\n";if(n<0){std::cerr<<rules.m_parserError.str();return 2;}std::vector<std::string>keys;std::ifstream kin(argv[3]);std::string line;while(std::getline(kin,line))keys.push_back(line);std::ifstream in(argv[2]);while(std::getline(in,line)){auto f=split(line,'\t');modsecurity::Transaction tx(&engine,&rules,nullptr);int conn=tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);int uri=tx.processURI("/orchard/nectarine","PATCH","1.1");tx.addRequestHeader("Host","orchard.invalid");std::cout<<"SETUP|"<<f[0]<<"|"<<conn<<"|"<<uri<<"\n";auto attach=[&](){if(f[2]!="-")for(auto&h:split(f[2],';')){auto i=h.find('=');tx.addResponseHeader(h.substr(0,i),h.substr(i+1));}};if(f[1]=="pre")attach();for(int p=1;p<=3;p++){if(p==2&&f[1]=="between")attach();int rc=p==1?tx.processRequestHeaders():p==2?tx.processRequestBody():tx.processResponseHeaders(200,"HTTP/1.1");std::cout<<"PHASE|"<<f[0]<<"|"<<p<<"|"<<rc<<"\n";for(auto&m:tx.m_rulesMessages){std::cout<<"MSG|"<<f[0]<<"|"<<p<<"|"<<m.m_rule.m_ruleId<<"|"<<m.m_message<<"|"<<m.m_data<<"|";bool first=true;for(auto&t:m.m_tags){if(!first)std::cout<<",";std::cout<<t;first=false;}std::cout<<"\n";}for(auto&k:keys){auto v=tx.m_collections.m_tx_collection->resolveFirst(k);std::cout<<"TX|"<<f[0]<<"|"<<p<<"|"<<k<<"|"<<(v?"present:"+*v:"missing")<<"\n";}}}}
