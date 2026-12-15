#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iomanip>
#include <iostream>
#include <string>

void dump(const modsecurity::Transaction &tx, const char *point) {
    std::cout << "point=" << point << " retained=" << tx.m_rulesMessages.size() << "\n";
    for (const auto &rm : tx.m_rulesMessages) {
        std::cout << "id=" << rm.m_rule.m_ruleId << " phase=" << rm.getPhase()
                  << " disruptive=" << rm.m_isDisruptive
                  << " match=" << std::quoted(rm.m_match)
                  << " message=" << std::quoted(rm.m_message)
                  << " data=" << std::quoted(rm.m_data)
                  << " reference=" << std::quoted(rm.m_reference) << "\n";
    }
}
int main(int argc, char **argv) {
    if (argc != 2) { std::cerr << "usage: client RULES\n"; return 2; }
    modsecurity::ModSecurity ms;
    std::cout << "runtime=" << ms.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "loaded=" << loaded << " parser_error=" << std::quoted(rules.m_parserError.str()) << "\n";
    if (loaded < 0) return 1;
    unsigned ordinal = 0;
    for (const char *method : {"apple", "pineapple", "pear", "APPLE", "apple", "pear"}) {
        modsecurity::Transaction tx(&ms, &rules, nullptr);
        std::cout << "transaction=" << ++ordinal << " uri=/fruit method=" << std::quoted(method) << " version=1.1\n";
        // Public API's second argument is the method (despite its header parameter name).
        int uri = tx.processURI("/fruit", method, "1.1");
        std::cout << "processURI=" << uri << "\n";
        dump(tx, "before_request_headers");
        int headers = tx.processRequestHeaders();
        std::cout << "processRequestHeaders=" << headers << "\n";
        dump(tx, "after_request_headers");
    }
}
