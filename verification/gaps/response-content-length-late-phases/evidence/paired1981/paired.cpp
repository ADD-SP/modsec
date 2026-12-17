#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <vector>
std::vector<std::string> split(const std::string&s){std::vector<std::string>v;size_t p=0,q;while((q=s.find('\t',p))!=std::string::npos){v.push_back(s.substr(p,q-p));p=q+1;}v.push_back(s.substr(p));return v;}
int main(int argc,char**argv){if(argc!=3)return 2;modsecurity::ModSecurity e;std::cout<<"VERSION "<<e.whoAmI()<<"\n";modsecurity::RulesSet r;int n=r.loadFromUri(argv[1]);std::cout<<"LOAD "<<n<<" "<<r.getParserError()<<"\n";if(n<0)return 3;std::ifstream f(argv[2]);std::string l;while(std::getline(f,l)){auto c=split(l);if(c.size()!=7)return 4;std::cout<<"CASE "<<c[0]<<"\n";modsecurity::Transaction t(&e,&r,nullptr);
std::cout<<"CONNECTION "<<t.processConnection("127.0.0.1",32000,"127.0.0.1",80)<<"\nURI "<<t.processURI(c[1].c_str(),"GET","1.1")<<"\n";
t.addRequestHeader("Host","produce.invalid");
std::cout<<"P1 "<<t.processRequestHeaders()<<"\nP2 "<<t.processRequestBody()<<"\n";
if(c[2]!="-")t.addResponseHeader("Content-Type",c[2]);
if(c[3]!="-")t.addResponseHeader("Content-Length",c[3]);
std::cout<<"P3 "<<t.processResponseHeaders(std::stoi(c[4]),"HTTP/1.1")<<"\n";
if(c[5]=="present")std::cout<<"APPEND "<<t.appendResponseBody((const unsigned char*)c[6].data(),c[6].size())<<"\n";
std::cout<<"P4 "<<t.processResponseBody()<<"\nP5 "<<t.processLogging()<<"\nSTATUS "<<t.m_httpCodeReturned<<"\n";
for(const auto&m:t.m_rulesMessages)std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" DATA "<<m.m_data<<"\n";
}}
