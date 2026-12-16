#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/collection/collections.h>
#include <modsecurity/collection/collection.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
static std::string hex(const std::string& s) {
 static const char d[]="0123456789abcdef"; std::string r;
 for(unsigned char c:s) {r+=d[c>>4];r+=d[c&15];} return r;
}
static void host(void*, const void* p) {
 std::cout << "HOST " << hex(static_cast<const char*>(p)) << "\n";
}
static void snapshot(modsecurity::Transaction& tx,const char* stage) {
 std::cout << "SNAP " << stage << "\n";
 for(const auto& m:tx.m_rulesMessages)
  std::cout<<"EVENT "<<m.m_rule.m_ruleId<<" "<<m.getPhase()<<" "<<hex(m.m_message)<<"|"<<hex(m.m_data)<<"\n";
 for(const char* key:{"saved","label"}) {
  auto value=tx.m_collections.m_tx_collection->resolveFirst(key);
  std::cout<<"TX "<<key<<" "<<(value?"present":"missing")<<" "<<(value?hex(*value):"-")<<"\n";
 }
}
int main(int argc,char** argv) {
 if(argc!=2)return 2;
 std::ifstream f(argv[1],std::ios::binary);
 if(!f)return 3;
 std::string bytes((std::istreambuf_iterator<char>(f)),std::istreambuf_iterator<char>());
 std::cout<<"CONFIG "<<hex(bytes)<<"\n";
 modsecurity::ModSecurity ms;
 ms.setServerLogCb(host,modsecurity::TextLogProperty);
 std::cout<<"VERSION "<<ms.whoAmI()<<"\n";
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<loaded<<" "<<hex(rules.getParserError())<<"\n";
 if(loaded<0)return 0;
 int index=0;
 for(const char* method:{"PUT","GET","PUT","PATCH","GET","PATCH","POST","DELETE"}) {
  std::cout<<"BEGIN "<<index++<<" "<<method<<"\n";
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  int rc=tx.processConnection("127.0.0.1",12400,"127.0.0.1",80);
  std::cout<<"RETURN connection "<<rc<<"\n";
  rc=tx.processURI("/nectarine",method,"1.1");
  std::cout<<"RETURN uri "<<rc<<"\n";
  rc=tx.processRequestHeaders(); std::cout<<"RETURN request_headers "<<rc<<"\n";
  snapshot(tx,"request_headers");
  rc=tx.processRequestBody(); std::cout<<"RETURN request_body "<<rc<<"\n";
  rc=tx.processResponseHeaders(200,"HTTP/1.1"); std::cout<<"RETURN response_headers "<<rc<<"\n";
  rc=tx.processResponseBody(); std::cout<<"RETURN response_body "<<rc<<"\n";
  rc=tx.processLogging(); std::cout<<"RETURN logging "<<rc<<"\n";
  snapshot(tx,"logging");std::cout<<"END\n";
 }
}
