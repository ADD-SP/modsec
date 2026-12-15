#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>
#include <iomanip>

// Discard callback payloads: observations below use only public in-memory records.
static void discard(void *, const void *) {}
int main() {
  modsecurity::ModSecurity engine;
  engine.setServerLogCb(discard);
  std::cout << "runtime=" << engine.whoAmI() << '\n';
  for (bool explicit_message : {true, false}) {
    for (int explicit_severity : {-1, 0, 4, 7}) {
      for (bool before : {true, false}) {
        for (int mode=0; mode<4; ++mode) {
          std::string updates;
          if (mode == 1) updates = "SecRuleUpdateActionById 42310 \"severity:CRITICAL,msg:'plum',tag:'peach'\"\n";
          if (mode == 2) updates = "SecRuleUpdateActionById 42310 \"severity:WARNING\"\nSecRuleUpdateActionById 42310 \"msg:'plum',severity:NOTICE,tag:'peach'\"\nSecRuleUpdateActionById 42310 \"severity:CRITICAL,msg:'grape',tag:'cherry'\"\n";
          if (mode == 3) updates = "SecRuleUpdateActionById 42310 \"severity:CRITICAL,msg:'grape',tag:'cherry'\"\nSecRuleUpdateActionById 42310 \"severity:NOTICE,msg:'plum',tag:'peach'\"\nSecRuleUpdateActionById 42310 \"severity:WARNING\"\n";
          std::string target = "SecRule REQUEST_METHOD \"@streq GET\" \"id:42310,phase:1,pass,tag:'orchard'";
          if (explicit_message) target += ",msg:'apple'";
          if (explicit_severity >= 0) target += ",severity:" + std::to_string(explicit_severity);
          target += "\"\n";
          std::string rules = "SecRuleEngine On\nSecAuditEngine Off\n";
          if (before) rules += updates;
          rules += target;
          rules += "SecRule REQUEST_METHOD \"@streq GET\" \"id:42311,phase:1,pass,msg:'pear',severity:6,tag:'lemon'\"\n";
          if (!before) rules += updates;
          rules += "SecRuleUpdateActionById 42399 \"severity:CRITICAL,msg:'banana',tag:'melon'\"\n";
          std::cout << "CASE message=" << explicit_message << " severity=" << explicit_severity << " placement=" << (before ? "before" : "after") << " mode=" << mode << "\nRULES\n" << rules << "END_RULES\n";
          modsecurity::RulesSet set;
          int load = set.load(rules.c_str());
          std::cout << "load=" << load << " error=" << std::quoted(set.getParserError()) << '\n';
          if (load < 0) continue;
          modsecurity::Transaction tx(&engine, &set, nullptr);
          auto conn = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
          auto uri = tx.processURI("/synthetic", "GET", "1.1");
          auto phase = tx.processRequestHeaders();
          std::cout << "connection=" << conn << " uri=" << uri << " phase=" << phase << " messages=" << tx.m_rulesMessages.size() << '\n';
          for (const auto &m : tx.m_rulesMessages) {
            std::cout << "message=" << std::quoted(m.m_message) << " severity=" << m.m_severity << " tags=";
            for (const auto &tag : m.m_tags) std::cout << std::quoted(tag) << ' ';
            std::cout << '\n';
          }
        }
      }
    }
  }
}
