#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>
#include <vector>

// Test-only adapter using public v3 APIs. Text logs arrive via the public callback.
static void logCallback(void *, const void *message) {
    if (message != nullptr) std::cout << "log\t" << static_cast<const char *>(message) << "\n";
}
int main(int argc, char **argv) {
    if (argc < 2) {
        std::cerr << "usage: native_runner RULES_OR_SETUP_FILE [METHOD [URI [HEADER VALUE]...]]\n";
        return 2;
    }
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("crs-offline-verification/0.1");
    engine.setServerLogCb(logCallback);
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load\t" << loaded << "\n";
    if (loaded < 0) { std::cerr << "profile_load_failed\t" << rules.m_parserError.str() << "\n"; return 1; }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    int rc = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    const char *method = argc >= 3 ? argv[2] : "GET";
    const char *uri = argc >= 4 ? argv[3] : "/offline-benign";
    if (rc >= 0) rc = tx.processURI(uri, method, "1.1");
    // Optional ordered header pairs follow method/URI; no default substitution.
    if (argc > 4 && (argc - 4) % 2 != 0) { std::cerr << "headers require name/value pairs\n"; return 2; }
    if (rc >= 0 && argc > 4) {
        for (int i = 4; i < argc; i += 2) {
            rc = tx.addRequestHeader(argv[i], argv[i + 1]);
            if (rc < 0) break;
        }
    }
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
