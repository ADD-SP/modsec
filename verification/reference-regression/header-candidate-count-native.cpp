#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <string>
#include <vector>

struct Input { const char *name; const char *a; const char *b; };
int main(int argc, char **argv) {
    if (argc != 3) { std::cerr << "usage: native FIXTURE MATCH_FRUIT\n"; return 1; }
    std::ifstream input(argv[1], std::ios::binary);
    std::ostringstream bytes; bytes << input.rdbuf();
    if (!input || bytes.str().empty()) return 2;
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("t874-native/1");
    std::cout << "runtime=" << engine.whoAmI() << "\nfixture=" << argv[1] << "\n";
    modsecurity::RulesSet rules;
    const int loaded = rules.load(bytes.str().c_str());
    std::cout << "load_raw=" << loaded << "\n";
    if (loaded < 0) { std::cerr << rules.getParserError(); return 3; }
    const char *fruit = argv[2];
    const std::vector<Input> cases = {
        {"first_only", fruit, nullptr}, {"second_only", nullptr, fruit},
        {"both", fruit, fruit}, {"neither", "apple", "apple"},
        {"after_both_first", fruit, "apple"}, {"after_one_neither", "apple", "apple"}
    };
    for (const auto &c : cases) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        const auto before = tx.m_collections.m_tx_collection->resolveFirst("fruit_count");
        const int conn = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        const int uri = tx.processURI("/synthetic", "GET", "1.1");
        const int ha = c.a ? tx.addRequestHeader("X-Fruit-A", c.a) : 0;
        const int hb = c.b ? tx.addRequestHeader("X-Fruit-B", c.b) : 0;
        const int phase = tx.processRequestHeaders();
        if (conn < 0 || uri < 0 || ha < 0 || hb < 0 || phase < 0) return 4;
        const auto value = tx.m_collections.m_tx_collection->resolveFirst("fruit_count");
        size_t markers = 0;
        for (const auto &m : tx.m_rulesMessages) if (m.m_rule.m_ruleId == 4611) ++markers;
        std::cout << "case=" << c.name << " A=" << (c.a ? c.a : "<absent>")
                  << " B=" << (c.b ? c.b : "<absent>") << " before=" << (before ? *before : "<absent>")
                  << " returns=" << conn << ',' << uri << ',' << ha << ',' << hb << ',' << phase
                  << " markers=" << markers << " messages=" << tx.m_rulesMessages.size()
                  << " final_TX=" << (value ? *value : "<absent>") << '\n';
        for (const auto &m : tx.m_rulesMessages)
            std::cout << "  id=" << m.m_rule.m_ruleId << " msg=" << m.m_message << " data=" << m.m_data << '\n';
    }
}
