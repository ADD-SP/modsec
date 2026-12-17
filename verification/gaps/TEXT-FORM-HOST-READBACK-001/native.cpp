#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <cassert>
std::string read(const char* p) { std::ifstream f(p); std::ostringstream b; b << f.rdbuf(); return b.str(); }
void discard(void*, const void*) {}
int main() {
 modsecurity::ModSecurity engine; engine.setServerLogCb(discard);
 std::cerr << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules; assert(rules.load(read("/tmp/t2557/rules.conf").c_str())>=0);
 auto body=read("/tmp/t2557/body.txt");
 for(int n=0;n<3;++n) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  assert(tx.processConnection("127.0.0.1",10000,"127.0.0.1",80)==1);
  assert(tx.processURI("/garden","POST","1.1")==1);
  assert(tx.addRequestHeader("Content-Type","multipart/form-data; boundary=herbs")==1);
  assert(tx.addRequestHeader("Content-Length",std::to_string(n==1?0:body.size()))==1);
  assert(tx.processRequestHeaders()==1);
  if(n!=1) assert(tx.appendRequestBody((const unsigned char*)body.data(),body.size())==1);
  assert(tx.processRequestBody()==1);
  assert(tx.processResponseHeaders(200,"HTTP/1.1")==1);
  assert(tx.processLogging()==1);
  for(auto &m:tx.m_rulesMessages) std::cout << n << ' ' << m.m_message << '\n';
 }
}
