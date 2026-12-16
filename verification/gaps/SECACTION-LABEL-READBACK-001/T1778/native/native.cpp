#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
#include <vector>
static std::string hex(const std::string &s) { static const char *d="0123456789abcdef"; std::string o; for(unsigned char c:s){o+=d[c>>4];o+=d[c&15];}return o; }
static void event(const char *channel,const modsecurity::RuleMessage &m) {std::cout<<channel<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";}
static void cb(void *,const void *p){event("callback",*static_cast<const modsecurity::RuleMessage *>(p));}
static void txvalues(modsecurity::Transaction &t,const char *stage){for(const char *key:{"copy","follow","label"}){auto v=t.m_collections.m_tx_collection->resolveFirst(key);std::cout<<"tx\t"<<stage<<"\t"<<key<<"\t"<<(v?"present":"missing")<<"\t"<<(v?hex(*v):"")<<"\n";}}
int main(int argc,char **argv){modsecurity::ModSecurity m; m.setServerLogCb(cb,modsecurity::RuleMessageLogProperty); std::cout<<"runtime\t"<<m.whoAmI()<<"\n";const bool inlined=argc>1 && std::string(argv[1])=="inline"; const bool original=argc>2 && std::string(argv[2])=="original"; for(int a=3;a<argc;++a){std::ifstream f(argv[a]);std::string bytes((std::istreambuf_iterator<char>(f)),{});std::cout<<"file\t"<<argv[a]<<"\t"<<hex(bytes)<<"\n";modsecurity::RulesSet rules;int r=inlined?rules.load(bytes.c_str(),argv[a]):rules.loadFromUri(argv[a]);std::cout<<"load\t"<<r<<"\t"<<hex(rules.getParserError())<<"\n";if(r<0)continue;int index=0;for(const char *fruit:{"loquat","quince","","loquat"}){std::cout<<"begin\t"<<index++<<"\t"<<fruit<<"\n";modsecurity::Transaction t(&m,&rules,nullptr);txvalues(t,"fresh");std::cout<<"connection\t"<<t.processConnection("127.0.0.1",19778,"127.0.0.1",80)<<"\n";std::cout<<"uri\t"<<t.processURI("/basket",original?(index==2?"POST":"GET"):"PATCH","1.1")<<"\n";t.addRequestHeader("Host","orchard.invalid");if(*fruit)t.addRequestHeader("X-Fruit",fruit);int p=t.processRequestHeaders();std::cout<<"phase\t1\t"<<p<<"\n";txvalues(t,"p1");p=t.processRequestBody();std::cout<<"phase\t2\t"<<p<<"\n";t.addResponseHeader("Content-Type","text/plain");p=t.processResponseHeaders(200,"HTTP/1.1");std::cout<<"phase\t3\t"<<p<<"\n";txvalues(t,"p3");p=t.processResponseBody();std::cout<<"phase\t4\t"<<p<<"\n";p=t.processLogging();std::cout<<"phase\t5\t"<<p<<"\n";txvalues(t,"final");for(const auto &msg:t.m_rulesMessages)event("retained",msg);std::cout<<"end\n";}}}
