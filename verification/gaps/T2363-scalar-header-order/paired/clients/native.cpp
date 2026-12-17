#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::vector<std::string> split(const std::string&s,char c){std::vector<std::string>v;std::stringstream f(s);std::string x;while(std::getline(f,x,c))v.push_back(x);return v;}
std::string hex(const std::string&s){const char*d="0123456789abcdef";std::string r;for(unsigned char c:s){r+=d[c>>4];r+=d[c&15];}return r;}
void snap(modsecurity::Transaction&t,const std::string&c,int p,int ret){std::cout<<"PHASE\t"<<c<<"\t"<<p<<"\t"<<ret<<"\n";int i=0;for(const auto&m:t.m_rulesMessages)std::cout<<"MSG\t"<<c<<"\t"<<p<<"\t"<<i++<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\t"<<m.m_severity<<"\n";}
int main(int argc,char**argv){if(argc!=3)return 2;modsecurity::ModSecurity e;std::cerr<<e.whoAmI()<<"\n";modsecurity::RulesSet r;int l=r.loadFromUri(argv[1]);std::cout<<"LOAD\t"<<(l>=0?"accepted":"rejected")<<"\n";if(l<0){std::cerr<<r.getParserError();return 3;}std::ifstream f(argv[2]);std::string line;while(std::getline(f,line)){auto a=split(line,'\t');modsecurity::Transaction t(&e,&r,nullptr);int u=t.processURI(a[2].c_str(),a[1].c_str(),"1.1");std::cout<<"URI\t"<<a[0]<<"\t"<<u<<"\n";if(a.size()>3&&a[3]!="-")for(auto h:split(a[3],';')){auto k=h.find('=');t.addRequestHeader(h.substr(0,k),h.substr(k+1));}snap(t,a[0],1,t.processRequestHeaders());snap(t,a[0],2,t.processRequestBody());} }
