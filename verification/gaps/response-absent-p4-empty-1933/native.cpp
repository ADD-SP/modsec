#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::vector<std::string> split(const std::string &s,char c) {std::vector<std::string> v;size_t p=0,q;while((q=s.find(c,p))!=std::string::npos){v.push_back(s.substr(p,q-p));p=q+1;}v.push_back(s.substr(p));return v;}
void view(modsecurity::Transaction &t,const char *at) {size_t n=t.getResponseBodyLength();const char *p=t.getResponseBody();std::cout<<"VIEW "<<at<<" len="<<n<<" body="<<std::string(p?p:"",n)<<" status="<<t.m_httpCodeReturned<<"\n";}
void append(modsecurity::Transaction &t,const std::string &s) {int r=t.appendResponseBody((const unsigned char*)s.data(),s.size());std::cout<<"APPEND len="<<s.size()<<" ret="<<r<<"\n";}
int main(int argc,char **argv){if(argc!=3)return 2;modsecurity::ModSecurity e;std::cout<<"VERSION "<<e.whoAmI()<<"\n";modsecurity::RulesSet r;int loaded=r.loadFromUri(argv[1]);std::cout<<"LOAD "<<loaded<<" "<<r.getParserError()<<"\n";if(loaded<0)return 3;std::ifstream f(argv[2]);std::string l;while(std::getline(f,l)){auto c=split(l,'\t');if(c.size()!=5)return 4;std::cout<<"CASE "<<c[0]<<"\n";modsecurity::Transaction t(&e,&r,nullptr);std::cout<<"CONNECTION "<<t.processConnection("127.0.0.1",32000,"127.0.0.1",80)<<"\n";std::cout<<"URI "<<t.processURI("/orchard","GET","1.1")<<"\n";t.addRequestHeader("Host","orchard.invalid");std::cout<<"P1 "<<t.processRequestHeaders()<<"\nP2 "<<t.processRequestBody()<<"\n";t.addResponseHeader("Content-Type",c[1]);if(c[3]=="early")append(t,c[4]);std::cout<<"P3 "<<t.processResponseHeaders(std::stoi(c[2]),"HTTP/1.1")<<"\n";if(c[3]=="update"){t.updateStatusCode(202);std::cout<<"UPDATE status="<<t.m_httpCodeReturned<<"\n";}if(c[3]!="absent"&&c[3]!="zero"&&c[3]!="early"){for(auto &s:split(c[4],'|'))append(t,s);}if(c[3]=="duplicate")append(t,"kiwi");view(t,"submitted");std::cout<<"P4 "<<t.processResponseBody()<<"\n";if(c[3]=="late")append(t,"kiwi");view(t,"after4");std::cout<<"P5 "<<t.processLogging()<<"\n";view(t,"after5");for(const auto &m:t.m_rulesMessages)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" DATA "<<m.m_data<<"\n";}}
