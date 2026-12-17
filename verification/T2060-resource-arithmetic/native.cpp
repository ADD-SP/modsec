#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
int main(int argc, char** argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "runtime=" << engine.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int count = rules.loadFromUri(argv[1]);
    std::cout << "load=" << count << "\n";
    if (count < 0) { std::cout << rules.getParserError() << "\n"; return 0; }
    const char* methods[] = {"POST","GET","PUT","GET","PATCH","GET","HEAD","GET","POST","GET"};
    for (int i=0; i<10; ++i) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        int uri = tx.processURI("/fruit", methods[i], "1.1");
        int phase = tx.processRequestHeaders();
        std::cout << "tx=" << i << " method=" << methods[i] << " uri=" << uri << " phase1=" << phase << "\n";
        for (const auto& m: tx.m_rulesMessages)
            std::cout << "record id=" << m.m_rule.m_ruleId << " msg=" << m.m_message << " data=" << m.m_data << "\n";
        std::cout << "tx=" << i << " phase2=" << tx.processRequestBody() << "\n";
        for (const auto& m: tx.m_rulesMessages)
            std::cout << "retained id=" << m.m_rule.m_ruleId << " msg=" << m.m_message << " data=" << m.m_data << "\n";
    }
}
