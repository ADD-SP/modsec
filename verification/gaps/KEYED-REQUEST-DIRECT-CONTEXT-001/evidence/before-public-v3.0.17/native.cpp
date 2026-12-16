#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <vector>
int main(int argc,char**argv){if(argc!=3 && argc!=4)return 2;modsecurity::ModSecurity e;modsecurity::RulesSet r;int n=r.loadFromUri(argv[1]);std::cout<<"VERSION\t"<<e.whoAmI()<<"\nLOAD\t"<<n<<'\n';if(n<0){std::cerr<<r.m_parserError.str();return 3;}
 std::ifstream in(argv[2]);std::string l;while(std::getline(in,l)){std::vector<std::string> f;size_t s=0,p;while((p=l.find('\t',s))!=std::string::npos){f.push_back(l.substr(s,p-s));s=p+1;}f.push_back(l.substr(s));if(f.size()%2!=1)return 4;
 modsecurity::Transaction t(&e,&r,nullptr);int c=t.processConnection("127.0.0.1",12345,"127.0.0.1",8080),u=t.processURI(argc==4?argv[3]:"/fruit-label-study","GET","1.1");for(size_t i=1;i<f.size();i+=2)t.addRequestHeader(f[i],f[i+1]);int p1=t.processRequestHeaders();for(size_t i=1;i<f.size();i+=2)t.addResponseHeader(f[i],f[i+1]);int p3=t.processResponseHeaders(200,"HTTP/1.1");std::cout<<"PHASE\t"<<f[0]<<'\t'<<c<<'\t'<<u<<'\t'<<p1<<'\t'<<p3<<'\n';for(const auto&m:t.m_rulesMessages)std::cout<<"MESSAGE\t"<<f[0]<<'\t'<<m.m_rule.m_ruleId<<'\t'<<m.m_message<<'\t'<<m.m_data<<'\n';
 }}

