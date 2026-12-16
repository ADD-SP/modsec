#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <string>
static void message(const char *kind, const modsecurity::RuleMessage &m) {
 std::cout << kind << " id=" << m.m_rule.m_ruleId << " msg=" << std::quoted(m.m_message) << " data=" << std::quoted(m.m_data) << '\n';
}
static void callback(void *, const void *p) { message("HOST", *static_cast<const modsecurity::RuleMessage *>(p)); }
static void readback(modsecurity::Transaction &t, const char *stage) {
 auto v=t.m_variableMatchedVar.resolveFirst(); auto n=t.m_variableMatchedVarName.resolveFirst();
 std::cout << "READ " << stage << " MATCHED_VAR=" << std::quoted(v?*v:"<absent>") << " MATCHED_VAR_NAME=" << std::quoted(n?*n:"<absent>");
 for (const char *key : {"fruit","hit","later","observed","unexpected","readback"}) { auto x=t.m_collections.m_tx_collection->resolveFirst(key); std::cout << " TX:" << key << '=' << std::quoted(x?*x:"<absent>"); }
 std::cout << '\n';
}
int main(int argc,char **argv) {
 if(argc!=3) { std::cerr << "usage: native RULES INPUTS\n"; return 2; }
 modsecurity::ModSecurity ms; ms.setServerLogCb(callback,modsecurity::RuleMessageLogProperty);
 std::cout << "VERSION " << ms.whoAmI() << '\n'; modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]); std::cout << "LOAD " << loaded << " ERROR " << std::quoted(rules.getParserError()) << '\n'; if(loaded<0) return 3;
 std::ifstream inputs(argv[2]); if(!inputs) return 4; std::string uri; int index=0;
 while(std::getline(inputs,uri)) {
  modsecurity::Transaction tx(&ms,&rules,nullptr); std::cout << "TX " << ++index << " URI " << std::quoted(uri) << '\n'; readback(tx,"fresh");
  std::cout << "CONNECTION " << tx.processConnection("127.0.0.1",12345,"127.0.0.1",8080) << '\n';
  std::cout << "URI_RESULT " << tx.processURI(uri.c_str(),"GET","1.1") << '\n';
  int headers=tx.processRequestHeaders(); std::cout << "HEADERS_RESULT " << headers << '\n'; readback(tx,"headers");
  for(const auto &m:tx.m_rulesMessages) message("RETAINED_HEADERS",m);
  int body=tx.processRequestBody(); std::cout << "BODY_RESULT " << body << '\n'; readback(tx,"body");
  for(const auto &m:tx.m_rulesMessages) message("RETAINED_BODY",m);
 }
}
