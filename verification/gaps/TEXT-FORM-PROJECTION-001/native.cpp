#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
#include "fixtures.h"
int main() {
 modsecurity::ModSecurity engine;
 std::cout << "VERSION " << engine.whoAmI() << '\n';
 modsecurity::RulesSet set;
 int loaded=set.load(rules.c_str());
 std::cout << "LOAD " << loaded << '\n';
 if(loaded<0) { std::cout << set.getParserError(); return 1; }
 for(const auto &[name,body]:cases) {
  std::cout << "CASE " << name << " bytes=" << body.size() << '\n';
  modsecurity::Transaction tx(&engine,&set,nullptr);
  tx.processURI("/garden","POST","1.1");
  tx.addRequestHeader("Content-Type","multipart/form-data; boundary=garden");
  tx.addRequestHeader("Content-Length",std::to_string(body.size()));
  std::cout << "HEADERS " << tx.processRequestHeaders() << '\n';
  std::cout << "APPEND " << tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()) << '\n';
  std::cout << "BODY " << tx.processRequestBody() << '\n';
  std::cout << "RESPONSE_HEADERS " << tx.processResponseHeaders(200,"HTTP/1.1") << '\n';
  modsecurity::ModSecurityIntervention it{}; it.status=200;
  std::cout << "INTERVENTION " << tx.intervention(&it) << " status=" << it.status << " disruptive=" << it.disruptive << '\n';
  for(const auto &m:tx.m_rulesMessages) std::cout << "MESSAGE " << m.m_message << '\n';
 }
}
