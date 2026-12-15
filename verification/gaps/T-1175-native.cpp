#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>

int main() {
  for (const std::string method : {"GET", "POST"}) {
    const std::string rules =
      "SecRuleEngine On\n"
      "SecRule REQUEST_METHOD \"@streq GET\" \"id:117501,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n"
      "SecRule REQUEST_METHOD \"@streq " + method + "\" \"id:117502,phase:1,pass,log,msg:'[c%{TX:fruit}d]|[d%{TX.fruit}d]|[m%{TX:missing}d]',logdata:'[c%{TX:fruit}d]|[d%{TX.fruit}d]|[m%{TX:missing}d]',tag:'fruit-%{TX:fruit}'\"\n";
    modsecurity::ModSecurity ms;
    modsecurity::RulesSet rs;
    const int loaded = rs.load(rules.c_str());
    modsecurity::Transaction tx(&ms, &rs, nullptr);
    const int uri = tx.processURI("/fruit", method.c_str(), "HTTP/1.1");
    const int phase = tx.processRequestHeaders();
    std::cout << "method=" << method << " load=" << loaded << " uri=" << uri
              << " phase1=" << phase << " records=" << tx.m_rulesMessages.size() << '\n';
    for (const auto &record : tx.m_rulesMessages) {
      std::cout << "id=" << record.m_rule.m_ruleId << " msg=" << record.m_message
                << " data=" << record.m_data << " tags=";
      for (const auto &tag : record.m_tags) std::cout << '[' << tag << ']';
      std::cout << '\n';
    }
  }
}
