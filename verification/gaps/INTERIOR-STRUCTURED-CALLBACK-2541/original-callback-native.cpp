#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
static void callback(void *, const void *payload) {
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(payload);
    std::cout << "callback\t" << m.m_rule.m_ruleId << '\t' << m.getPhase() << '\t' << m.m_message << '\t' << m.m_data << '\n';
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(callback, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    std::cerr << engine.whoAmI() << '\n';
    if (rules.loadFromUri(argv[1]) < 0) {
        std::cerr << rules.getParserError();
        return 3;
    }
    for (int run = 0; run < 3; ++run) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        const char *uri = run == 2 ? "/grove?pear=fig" : "/grove?Nectarine=pear&nashi=fig&nectarine=plum&basket=Medlar&harvest=Guava";
        tx.processURI(uri, run == 2 ? "GET" : "Salak", "HTTP/1.1");
        for (int phase = 1; phase <= 2; ++phase) {
            int result = phase == 1 ? tx.processRequestHeaders() : tx.processRequestBody();
            std::cout << "run=" << run << " phase=" << phase << " continue=" << (result == 1) << '\n';
            for (const auto &m : tx.m_rulesMessages)
                std::cout << m.m_rule.m_ruleId << '\t' << m.m_message << '\t' << m.m_data << '\t' << m.m_rule.m_accuracy << '\t' << m.m_rule.m_maturity << '\n';
        }
    }
}
