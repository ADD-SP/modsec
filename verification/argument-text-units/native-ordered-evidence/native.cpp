#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/rule_message.h"
static std::string read(const std::string &p) { std::ifstream f(p); if(!f) throw std::runtime_error(p); std::ostringstream s; s << f.rdbuf(); return s.str(); }
int main(int argc, char **argv) {
 if(argc < 4) return 2;
 modsecurity::ModSecurity ms; modsecurity::RulesSet rules;
 std::cout << "runtime=" << ms.whoAmI() << '\n';
 for(int i=3;i<argc;i++) {
   std::string path=argv[i]; int rc=rules.load(read(path).c_str(),path);
   std::cout << "load=" << path << " rc=" << rc << " mode=" << rules.m_secRuleEngine << " error=" << rules.getParserError() << '\n';
   if(rc<0) return 1;
   for(int phase=0;phase<8;phase++) {
     auto *rs=rules.m_rulesSetPhases[phase];
     for(size_t j=0;j<rs->size();j++) {
       const auto *r=dynamic_cast<const modsecurity::RuleWithActions *>(rs->at(j).get());
       if(r) std::cout << "  retained=" << r->m_ruleId << " native_phase_index=" << phase << " origin=" << r->getFileName() << '\n';
     }
   }
 }
 for(int n=0;n<3;n++) {
   const char *method=n==1?"PLUM":argv[1]; const char *uri=n==1?"/fruit?fruit=PLUM":argv[2];
   modsecurity::Transaction tx(&ms,&rules,nullptr);
   int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
   int u=tx.processURI(uri,method,"1.1"); tx.addRequestHeader("Host","localhost"); int h=tx.processRequestHeaders();
   std::cout << "tx=" << n << " method=" << method << " uri=" << uri << " connection=" << c << " uri_rc=" << u << " headers_rc=" << h << " messages=" << tx.m_rulesMessages.size() << '\n';
   for(const auto &m:tx.m_rulesMessages) std::cout << "  id=" << m.m_rule.m_ruleId << " origin=" << m.m_rule.getFileName() << " phase=" << m.getPhase() << " message=" << m.m_message << " data=" << m.m_data << " reference=" << m.m_reference << " match=" << m.m_match << '\n';
 }
}
