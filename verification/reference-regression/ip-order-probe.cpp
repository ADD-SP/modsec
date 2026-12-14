#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) {
        std::cout << rules.getParserError() << '\n';
        return 0;
    }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    if (tx.processConnection("198.51.100.71", 32123, "203.0.113.9", 8080) < 0 ||
        tx.processURI("/probe", "GET", "1.1") < 0) return 3;
    const int rc = tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention{};
    const bool has_intervention = tx.intervention(&intervention);
    std::cout << "request_headers_rc=" << rc
              << " intervention=" << has_intervention
              << " status=" << (has_intervention ? intervention.status : 0) << '\n';
}
