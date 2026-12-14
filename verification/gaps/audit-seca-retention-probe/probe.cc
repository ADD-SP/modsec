#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <string>
using namespace modsecurity;
void cb(void*, const void* p) {
 if (!p) return;
 auto *m = static_cast<const RuleMessage*>(p);
 std::cout << "CALL id=" << m->m_rule.m_ruleId << " message=" << m->m_message << " save=" << m->m_saveMessage << " noaudit=" << m->m_noAuditLog << "\n";
}
int main(int argc,char**argv) {
 ModSecurity ms; ms.setConnectorInformation("synthetic probe"); ms.setServerLogCb(cb, RuleMessageLogProperty);
 RulesSet rules; std::ifstream f(argv[1]); std::string source((std::istreambuf_iterator<char>(f)),{}); if(rules.load(source.c_str(), argv[1])<0){std::cerr<<rules.m_parserError.str();return 2;}
 if (argc > 2) { std::cout << "loaded=1\n"; return 0; }
 Transaction tx(&ms,&rules,"probe",nullptr);
 tx.processConnection("127.0.0.1",12345,"127.0.0.1",80); tx.processURI("/", "GET", "HTTP/1.1");
 tx.addRequestHeader("Host","localhost"); tx.processRequestHeaders(); tx.processRequestBody();
 tx.processResponseHeaders(200,"HTTP/1.1"); tx.processResponseBody(); tx.processLogging();
 std::cout<<"stored="<<tx.m_rulesMessages.size()<<"\n";
 for (const auto &m: tx.m_rulesMessages) std::cout<<"STORED id="<<m.m_rule.m_ruleId<<" message="<<m.m_message<<" save="<<m.m_saveMessage<<" noaudit="<<m.m_noAuditLog<<"\n";
}
