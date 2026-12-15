#include <string_view>

#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>

int main() {
    const char *fixture =
        "SecRuleEngine On\n"
        "SecRule REQUEST_METHOD \"@streq POST\" "
        "\"id:87651,phase:1,log,msg:'fruit-kiwi-marker',tag:'fruit-pear-marker'";

    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("local-syntax-probe");
    modsecurity::RulesSet rules;
    const int loaded = rules.load(fixture);
    std::cout << "load=" << loaded << " parser_error=" << rules.m_parserError.str() << '\n';
    if (loaded < 0) {
        return 0;
    }

    modsecurity::Transaction transaction(&engine, &rules, nullptr);
    transaction.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    transaction.processURI("/", "POST", "1.1");
    std::cout << "processRequestHeaders=" << transaction.processRequestHeaders() << '\n';
    for (const auto &message : transaction.m_rulesMessages) {
        std::cout << "rule=" << message.m_rule.m_ruleId << " message=" << message.m_message
                  << " tags=";
        for (const auto &tag : message.m_tags) {
            std::cout << tag << ',';
        }
        std::cout << '\n';
    }
}
