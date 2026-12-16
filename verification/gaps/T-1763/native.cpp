#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <vector>
std::string hex(const std::string &s){static const char*d="0123456789abcdef";std::string o;for(unsigned char c:s){o+=d[c>>4];o+=d[c&15];}return o;}
std::string event(const modsecurity::RuleMessage&m){return std::to_string(m.m_rule.m_ruleId)+" "+std::to_string(m.getPhase())+" "+hex(m.m_message)+" "+hex(m.m_data);}
void callback(void*ctx,const void*msg){static_cast<std::vector<std::string>*>(ctx)->push_back(event(*static_cast<const modsecurity::RuleMessage*>(msg)));}
void read(modsecurity::Transaction&t,const std::string&stage){for(const char*key:{"absent","fruit","copy","before","after"}){auto v=t.m_collections.m_tx_collection->resolveFirst(key);std::cout<<"READ "<<stage<<" "<<key<<" "<<(v?1:0)<<" "<<(v?hex(*v):"")<<"\n";}}
int main(int argc,char**argv){if(argc!=3)return 2;std::ifstream cfg(argv[1],std::ios::binary);std::ostringstream b;b<<cfg.rdbuf();if(!cfg)return 3;std::ifstream input(argv[2]);if(!input)return 4;
modsecurity::ModSecurity e;e.setServerLogCb(callback,modsecurity::RuleMessageLogProperty);
std::cout<<"VERSION "<<e.whoAmI()<<"\n";modsecurity::RulesSet rules;int load=rules.load(b.str().c_str());std::cout<<"LOAD "<<load<<" "<<hex(rules.getParserError())<<"\n";if(load<0)return 0;
std::string line;int index=0;while(std::getline(input,line)){auto split=line.find('\t');if(split==std::string::npos)return 5;auto method=line.substr(0,split),fruit=line.substr(split+1);std::vector<std::string>calls;modsecurity::Transaction tx(&e,&rules,&calls);std::cout<<"TX "<<index++<<" "<<method<<" "<<fruit<<"\n";read(tx,"initial");std::cout<<"CONNECT "<<tx.processConnection("127.0.0.1",18740,"127.0.0.1",80)<<"\nURI "<<tx.processURI("/orchard",method.c_str(),"1.1")<<"\n";tx.addRequestHeader("Host","orchard.local");if(fruit!="-")tx.addRequestHeader("X-Fruit",fruit);std::cout<<"PHASE 1 "<<tx.processRequestHeaders()<<"\n";read(tx,"phase1");std::cout<<"PHASE 2 "<<tx.processRequestBody()<<"\n";tx.addResponseHeader("Content-Type","text/plain");std::cout<<"PHASE 3 "<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";read(tx,"phase3");std::cout<<"PHASE 4 "<<tx.processResponseBody()<<"\nPHASE 5 "<<tx.processLogging()<<"\n";read(tx,"final");for(const auto&m:tx.m_rulesMessages)std::cout<<"RETAINED "<<event(m)<<"\n";for(const auto&c:calls)std::cout<<"CALLBACK "<<c<<"\n";}}
