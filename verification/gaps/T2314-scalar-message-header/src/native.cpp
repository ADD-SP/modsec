#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::string hex(const std::string&s){const char*d="0123456789abcdef";std::string o;for(unsigned char c:s){o+=d[c>>4];o+=d[c&15];}return o;}
std::vector<std::string> split(std::string s,char d){std::vector<std::string>r;size_t a=0,b;while((b=s.find(d,a))!=std::string::npos){r.push_back(s.substr(a,b-a));a=b+1;}r.push_back(s.substr(a));return r;}
int main(int argc,char**argv){if(argc!=3)return 2;modsecurity::ModSecurity e;std::cerr<<e.whoAmI()<<"\n";modsecurity::RulesSet rules;int l=rules.loadFromUri(argv[1]);std::cout<<"LOAD\t"<<(l<0?"reject":"accept")<<"\n";if(l<0){std::cerr<<rules.getParserError()<<"\n";return 0;}std::ifstream f(argv[2]);std::string line;while(std::getline(f,line)){auto v=split(line,'\t');modsecurity::Transaction tx(&e,&rules,nullptr);std::cout<<"SETUP\t"<<v[0]<<"\t"<<tx.processConnection("127.0.0.1",12000,"127.0.0.1",8080)<<"\t"<<tx.processURI(v[2].c_str(),v[1].c_str(),"1.1")<<"\n";tx.addRequestHeader("Host","localhost");if(v[3]!="-")for(auto h:split(v[3],';')){auto k=h.find('=');tx.addRequestHeader(h.substr(0,k),h.substr(k+1));}for(int phase=1;phase<=5;++phase){int r=0;if(phase==1)r=tx.processRequestHeaders();if(phase==2)r=tx.processRequestBody();if(phase==3)r=tx.processResponseHeaders(200,"HTTP/1.1");if(phase==4)r=tx.processResponseBody();if(phase==5)r=tx.processLogging();std::cout<<"RETURN\t"<<v[0]<<"\t"<<phase<<"\t"<<r<<"\n";std::cout<<"SNAP\t"<<v[0]<<"\t"<<phase;for(const auto&m:tx.m_rulesMessages)std::cout<<"\t"<<m.m_rule.m_ruleId<<":"<<hex(m.m_message)<<":"<<hex(m.m_data);std::cout<<"\n";}}}
