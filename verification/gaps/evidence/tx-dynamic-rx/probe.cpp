#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>
int main() {
    modsecurity::ModSecurity engine;
    std::cout << "runtime=" << engine.whoAmI() << "\n";
    const char *rules = R"RULES(
SecRuleEngine On
SecAuditEngine Off
SecAction "id:710001,phase:1,pass,nolog,setvar:'tx.label=%{REQUEST_HEADERS:X-Label}'"
SecRule TX:label "@streq apple" "id:710002,phase:1,pass,log,msg:'TX_APPLE'"
SecRule TX:label "@streq pear" "id:710003,phase:1,pass,log,msg:'TX_PEAR'"
SecRule REQUEST_HEADERS:X-Input "@rx apple" "id:710004,phase:1,pass,log,msg:'LITERAL_MATCH'"
SecRule REQUEST_HEADERS:X-Input "@rx pear" "id:710005,phase:1,pass,log,msg:'LITERAL_MISS'"
SecRule REQUEST_HEADERS:X-Input "@rx %{TX.label}" "id:710006,phase:1,pass,log,msg:'TX_OPERAND_MATCH'"
)RULES";
    std::cout << "rules_begin\n" << rules << "rules_end\n";
    modsecurity::RulesSet rs;
    int load = rs.load(rules);
    std::cout << "load=" << load << " error=" << rs.getParserError() << "\n";
    if (load < 0) return 1;
    for (const char *label : {"apple", "pear"}) {
        modsecurity::Transaction tx(&engine, &rs, nullptr);
        int conn = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        int uri = tx.processURI("/fruit", "GET", "1.1");
        tx.addRequestHeader(std::string("Host"), std::string("local.invalid"));
        tx.addRequestHeader(std::string("X-Label"), std::string(label));
        tx.addRequestHeader(std::string("X-Input"), std::string("apple"));
        int headers = tx.processRequestHeaders();
        std::cout << "tx label=" << label << " input=apple connection=" << conn
                  << " uri=" << uri << " headers=" << headers << "\n";
        for (const auto &msg : tx.m_rulesMessages)
            std::cout << "message=" << msg.m_message << " match=" << msg.m_match << "\n";
    }

    const char *missingRules = R"RULES(
SecRuleEngine On
SecAuditEngine Off
SecRule REQUEST_HEADERS:X-Input "@rx %{TX.absent}" "id:710007,phase:1,pass,log,msg:'MISSING_TX_OPERAND'"
)RULES";
    modsecurity::RulesSet missingSet;
    const int missingLoad = missingSet.load(missingRules);
    std::cout << "missing_rules_load=" << missingLoad << " error="
              << missingSet.getParserError() << "\n";
    if (missingLoad >= 0) {
        modsecurity::Transaction tx(&engine, &missingSet, nullptr);
        tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        tx.processURI("/fruit", "GET", "1.1");
        tx.addRequestHeader(std::string("Host"), std::string("local.invalid"));
        tx.addRequestHeader(std::string("X-Input"), std::string("apple"));
        const int headers = tx.processRequestHeaders();
        std::cout << "missing_tx input=apple headers=" << headers << "\n";
        for (const auto &msg : tx.m_rulesMessages)
            std::cout << "missing_tx_message=" << msg.m_message << " match="
                      << msg.m_match << "\n";
    }

    modsecurity::RulesSet malformedSet;
    const int malformedLoad = malformedSet.load(R"RULES(
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Input "@rx ([" "id:710008,phase:1,pass,nolog"
)RULES");
    std::cout << "malformed_static_load=" << malformedLoad << " error="
              << malformedSet.getParserError() << "\n";
}
