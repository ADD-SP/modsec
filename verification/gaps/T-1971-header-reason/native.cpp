#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <string>
int main(int argc,char**argv){modsecurity::ModSecurity m;modsecurity::RulesSet r;std::cout<<m.whoAmI()<<"\n";if(argc!=3||r.loadFromUri(argv[1])<0)return 2;std::ifstream in(argv[2]);std::string v;while(std::getline(in,v)){modsecurity::Transaction t(&m,&r,nullptr);t.processConnection("127.0.0.1",1,"127.0.0.1",80);t.processURI("/label","GET","1.1");t.addRequestHeader("X-Label",v);t.processRequestHeaders();t.processRequestBody();t.processResponseHeaders(200,"HTTP/1.1");t.processResponseBody();t.processLogging();std::cout<<"case="<<v<<" count="<<t.m_rulesMessages.size();for(auto const& x:t.m_rulesMessages)std::cout<<" id="<<x.m_rule.m_ruleId<<" match="<<x.m_match<<" reference="<<x.m_reference;std::cout<<"\n";}}
