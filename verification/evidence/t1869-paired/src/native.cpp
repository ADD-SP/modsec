#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <iostream>
#include <iomanip>
#include <sstream>
std::string hex(const std::string &s) { std::ostringstream o; for(unsigned char c:s) o<<std::hex<<std::setw(2)<<std::setfill('0')<<(unsigned)c; return o.str(); }
void logger(void*,const void*) {} // Host callback deliberately silent; retained messages are printed below.
int main(int argc,char **argv) {
 if(argc<2) return 2;
 modsecurity::ModSecurity engine; engine.setServerLogCb(logger);
 modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 int loaded=rules.loadFromUri(argv[1]); std::cout<<"LOAD "<<loaded<<"\n";
 if(loaded<0) {std::cout<<"ERROR "<<hex(rules.getParserError())<<"\n";return 0;}
 const char *hit=argc>2?argv[2]:"PUT"; int i=0; for(auto method:{hit,"POST",hit}) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  int uri=tx.processURI("/orchard",method,"1.1"); int phase=tx.processRequestHeaders();
  std::cout<<"TX "<<i++<<" "<<method<<" URI "<<uri<<" PHASE "<<phase<<"\n";
  for(const auto &m:tx.m_rulesMessages) std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<hex(m.m_message)<<" "<<hex(m.m_data)<<"\n";
  for(auto key:{"fruit","late"}) {auto v=tx.m_collections.m_tx_collection->resolveFirst(key);std::cout<<"VALUE "<<key<<" "<<(v?hex(*v):"MISSING")<<"\n";}
 }
}
