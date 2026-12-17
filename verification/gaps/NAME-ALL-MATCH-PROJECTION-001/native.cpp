#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <cassert>
std::string read(const char* p) { std::ifstream f(p); assert(f); std::ostringstream b; b << f.rdbuf(); return b.str(); }
void discard(void*, const void*) {}
int main(int argc, char** argv) {
 modsecurity::ModSecurity engine; engine.setServerLogCb(discard);
 std::cerr << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules;
 assert(rules.load(read("verification/gaps/NAME-ALL-MATCH-PROJECTION-001/rules.conf").c_str())>=0);
 auto body=read(argc == 2 ? argv[1] : "verification/gaps/NAME-ALL-MATCH-PROJECTION-001/body.txt");
 for(int n=0;n<2;++n) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  assert(tx.processURI("/garden","POST","1.1")==1);
  assert(tx.addRequestHeader("Content-Type","multipart/form-data; boundary=garden")==1);
  assert(tx.addRequestHeader("Content-Length",std::to_string(body.size()))==1);
  assert(tx.processRequestHeaders()==1);
  assert(tx.appendRequestBody((const unsigned char*)body.data(),body.size())==1);
  assert(tx.processRequestBody()==1);
  assert(tx.processResponseHeaders(200,"HTTP/1.1")==1);
  assert(tx.processLogging()==1);
  for(auto &m:tx.m_rulesMessages) std::cout << n << ' ' << m.m_message << '\n';
 }
}
