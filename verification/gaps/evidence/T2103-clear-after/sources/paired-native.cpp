#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/rule_message.h"
#include "modsecurity/collection/collection.h"
static std::string hex(const std::string &s) { std::ostringstream o; for(unsigned char c:s) o<<std::hex<<std::setw(2)<<std::setfill('0')<<(int)c; return o.str(); }
static void snap(modsecurity::Transaction &tx,int n,int phase,int rc) {
 std::cout<<"SNAP "<<n<<" "<<phase<<" "<<rc<<"\n";
 for(const auto &m:tx.m_rulesMessages) {
  std::cout<<"MSG "<<m.m_rule.m_ruleId<<" "<<hex(m.m_message)<<" "<<hex(m.m_data)<<" ";
  for(const auto &t:m.m_tags) std::cout<<hex(t)<<",";
  std::cout<<"\n";
 }
 std::cout<<"END\n";
}
int main(int argc,char**argv) {
 if(argc<2) return 2;
 modsecurity::ModSecurity ms; modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<ms.whoAmI()<<"\n";
 int rc=rules.loadFromUri(argv[1]); std::cout<<"LOAD "<<rc<<" "<<rules.getParserError()<<"\n"; if(rc<0) return 0;
 if(argc==3 && std::string(argv[2])=="--seed-empty") {
 std::cout<<"SEED public-store empty label in quince rc="<<ms.m_resource_collection->storeOrUpdateFirst("label","quince",rules.m_secWebAppId.m_value,"")<<"\n";
 }
 const char* fruits[]={"quince","fig","quince","fig","pear"};
 for(int n=0;n<5;n++) {
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  std::cout<<"INPUT "<<n<<" GET /orchard/check "<<fruits[n]<<"\n";
  snap(tx,n,0,tx.processConnection("127.0.0.1",12345,"127.0.0.1",80));
  std::cout<<"URI "<<tx.processURI("/orchard/check","GET","1.1")<<"\n";
  tx.addRequestHeader("Host","localhost"); tx.addRequestHeader("X-Fruit",fruits[n]);
  snap(tx,n,1,tx.processRequestHeaders());
  snap(tx,n,2,tx.processRequestBody());
  tx.addResponseHeader("Content-Type","text/plain");
  snap(tx,n,3,tx.processResponseHeaders(200,"HTTP/1.1"));
  snap(tx,n,4,tx.processResponseBody());
  snap(tx,n,5,tx.processLogging());
 }
}
