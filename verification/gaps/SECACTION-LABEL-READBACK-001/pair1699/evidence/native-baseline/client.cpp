#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/collection/collection.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <string>
static void callback(void *, const void *p) {
 const auto &r=*static_cast<const modsecurity::RuleMessage *>(p);
 std::cout<<"CALLBACK id="<<r.m_rule.m_ruleId<<" msg="<<std::quoted(r.m_message)<<" data="<<std::quoted(r.m_data)<<"\n";
}
int main(int argc,char **argv) {
 if(argc!=3) { std::cerr<<"client CONFIG INPUT\n"; return 2; }
 modsecurity::ModSecurity m; m.setServerLogCb(callback,modsecurity::RuleMessageLogProperty);
 std::cout<<"VERSION "<<m.whoAmI()<<"\n";
 modsecurity::RulesSet rules; int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<loaded<<" error="<<std::quoted(rules.m_parserError.str())<<"\n";
 if(loaded<0) return 3;
 std::ifstream in(argv[2]); std::string method,uri,version;
 if(!(in>>method>>uri>>version)) {std::cerr<<"input read failed\n";return 4;}
 std::string nextMethod=method,nextUri=uri,nextVersion=version;
 std::string a,b,c; if(in>>a>>b>>c) {nextMethod=a;nextUri=b;nextVersion=c;}
 for(int fresh=0;fresh<2;fresh++) {
  if(fresh==1) {method=nextMethod;uri=nextUri;version=nextVersion;}
  modsecurity::Transaction tx(&m,&rules,nullptr);
  std::cout<<"FRESH retained="<<tx.m_rulesMessages.size()<<"\n";
  for(const char *key:{"label","effect","meta","sourceid","order","readback"}) {
   auto v=tx.m_collections.m_tx_collection->resolveFirst(key);
   std::cout<<"FRESHVAR "<<key<<" "<<(v?"present ":"absent ");if(v)std::cout<<std::quoted(*v);std::cout<<"\n";
  }
  std::cout<<"TX "<<fresh<<" CONNECTION "<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
  std::cout<<"URI "<<tx.processURI(uri.c_str(),method.c_str(),version.c_str())<<"\n";
  for(int call=0;call<2;call++) {
   std::cout<<"CALL "<<call<<" BEGIN\n";
   int result=tx.processRequestHeaders(); std::cout<<"RETURN "<<result<<"\n";
   int i=0; for(const auto &r:tx.m_rulesMessages) std::cout<<"RETAINED "<<i++<<" id="<<r.m_rule.m_ruleId<<" msg="<<std::quoted(r.m_message)<<" data="<<std::quoted(r.m_data)<<"\n";
   for(const char *key:{"label","effect","meta","sourceid","order","readback"}) {
    auto v=tx.m_collections.m_tx_collection->resolveFirst(key);
    std::cout<<"TXVAR "<<key<<" "<<(v?"present ":"absent "); if(v)std::cout<<std::quoted(*v);std::cout<<"\n";
   }
  }
 }
}
