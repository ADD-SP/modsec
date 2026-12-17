// Unmodified v3.0.17 public APIs; only this directory's synthetic fixtures.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
static void log(void *, const void *data) {
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(data);
    std::cout << "delivery=" << m.m_rule.m_ruleId << ':' << m.m_message << '\n';
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream input(argv[1]);
    if (!input) return 2;
    std::string source((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(log, modsecurity::RuleMessageLogProperty);
    std::cout << "runtime=" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    if (rules.load(source.c_str()) < 0) {
        std::cout << "load=rejected\n" << rules.getParserError();
        return 0;
    }
    std::cout << "load=accepted\n";
    for (const auto *method : {"HEAD", "PUT", "HEAD"}) {
        std::cout << "method=" << method << '\n';
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        if (tx.processConnection("127.0.0.1", 10000, "127.0.0.1", 80) != 1 ||
            tx.processURI("/garden", method, "1.1") != 1) return 3;
        int result = tx.processRequestHeaders();
        std::cout << "continue=" << (result == 1) << '\n';
        for (const auto &m : tx.m_rulesMessages)
            std::cout << "retained=" << m.m_rule.m_ruleId << ':' << m.m_message << '\n';
    }
}
