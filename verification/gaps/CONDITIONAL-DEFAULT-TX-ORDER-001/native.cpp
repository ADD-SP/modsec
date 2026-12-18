#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <cstdlib>
#include <iostream>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << " error=" << rules.getParserError() << '\n';
    if (loaded < 0) return 3;
    for (const char *method : {"POST", "GET", "POST"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
        tx.processURI("/synthetic", method, "1.1");
        const int result = tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention intervention{};
        intervention.status = 200;
        const bool interrupted = tx.intervention(&intervention);
        std::cout << "method=" << method << " result=" << result
                  << " interrupted=" << interrupted << " status=" << intervention.status;
        for (const char *key : {"fruit", "copy", "count"}) {
            auto value = tx.m_collections.m_tx_collection->resolveFirst(key);
            std::cout << ' ' << key << '=' << (value ? '[' + *value + ']' : "<absent>");
        }
        std::cout << '\n';
        free(intervention.url);
        free(intervention.log);
    }
}
