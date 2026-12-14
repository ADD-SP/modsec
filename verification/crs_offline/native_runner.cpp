#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>

// Test-only adapter for benign in-process transactions against public v3 APIs.
int main(int argc, char **argv) {
    if (argc != 2) {
        std::cerr << "usage: native_runner RULES_OR_SETUP_FILE\n";
        return 2;
    }
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("crs-offline-verification/0.1");
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load\t" << loaded << "\n";
    if (loaded < 0) return 1;
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    int rc = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    if (rc >= 0) rc = tx.processURI("/offline-benign", "HTTP/1.1", "GET");
    if (rc >= 0) rc = tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention{};
    const bool disrupted = tx.intervention(&intervention);
    std::cout << "request_headers\t" << rc << "\tintervention=" << disrupted
              << "\tstatus=" << (disrupted ? intervention.status : 0) << "\n";
    for (const auto &message : tx.m_rulesMessages) {
        std::cout << "rule\t" << message.m_rule.m_ruleId << "\tphase=" << message.getPhase() << "\n";
    }
    tx.processLogging();
    return rc < 0 ? 1 : 0;
}
