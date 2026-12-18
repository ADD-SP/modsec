// Public API observations only; inert local paths are never followed.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <fstream>
#include <iterator>
#include <cstdlib>
#include <iostream>
#include <string>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream input(argv[1]);
    if (!input) return 3;
    std::string source((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    if (rules.load(source.c_str(), "order-control") < 0) {
        std::cout << "load=rejected\n";
        return 1;
    }
    for (const char *method : {"GET", "POST", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/fruit", method, "1.1");
        int phase = tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention it{};
        it.status = 200;
        bool intervention = tx.intervention(&it);
        auto fruit = tx.m_collections.m_tx_collection->resolveFirst("fruit");
        std::cout << "method=" << method << ";phase=" << phase
            << ";intervention=" << intervention << ";status=" << it.status
            << ";url=" << (it.url ? it.url : "")
            << ";fruit=" << (fruit ? *fruit : "") << ";messages=" << tx.m_rulesMessages.size() << '\n';
        for (const auto &m : tx.m_rulesMessages)
            std::cout << "id=" << m.m_rule.m_ruleId << ";msg=" << m.m_message
                << ";data=" << m.m_data << ";disruptive=" << m.m_isDisruptive << '\n';
        std::free(it.url);
        std::free(it.log);
    }
}
