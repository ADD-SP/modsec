#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <memory>
#include <vector>
int main(int argc,char**argv){if(argc!=3)return 2;std::string root=argv[1],line,current;std::ifstream in(root+"/inputs.tsv");std::getline(in,line);modsecurity::ModSecurity ms;std::cerr<<ms.whoAmI()<<"\n";std::unique_ptr<modsecurity::RulesSet> rules;
while(std::getline(in,line)){std::istringstream ss(line);std::vector<std::string> f;std::string v;while(std::getline(ss,v,'\t'))f.push_back(v);if(f.size()!=6)return 3;
auto c=f[0],i=f[1];if(c!=argv[2])continue;if(c!=current){current=c;rules=std::make_unique<modsecurity::RulesSet>();int n=rules->loadFromUri((root+"/cases/"+c+".conf").c_str());if(n<0){std::cout<<"LOAD\t"<<c<<"\tERR\t"<<rules->getParserError()<<"\n";rules.reset();}else std::cout<<"LOAD\t"<<c<<"\tOK\n";}if(!rules)continue;
modsecurity::Transaction tx(&ms,rules.get(),nullptr);int n=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);std::cout<<"RETURN\t"<<c<<"\t"<<i<<"\tconnection\t"<<n<<"\n";
n=tx.processURI(f[3].c_str(),f[2].c_str(),"1.1");std::cout<<"URI\t"<<c<<"\t"<<i<<"\t"<<n<<"\n";tx.addRequestHeader("Host","fruit.invalid");if(f[4]!="-")tx.addRequestHeader("X-Route",f[4]);if(f[5]!="-")tx.addRequestHeader("X-Label",f[5]=="~"?"":f[5]);
for(int p=1;p<=5;++p){switch(p){case 1:n=tx.processRequestHeaders();break;case 2:n=tx.processRequestBody();break;case 3:n=tx.processResponseHeaders(200,"HTTP/1.1");break;case 4:n=tx.processResponseBody();break;default:n=tx.processLogging();}std::cout<<"RETURN\t"<<c<<"\t"<<i<<"\t"<<p<<"\t"<<n<<"\n";for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG\t"<<c<<"\t"<<i<<"\t"<<p<<"\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";}
}}
