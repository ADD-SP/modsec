// Ordinary, in-memory public API observation; no native source changes.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <iomanip>
#include <stdexcept>
struct Host {
    const modsecurity::Transaction *tx = nullptr;
    unsigned count = 0;
};
static void callback(void *opaque, const void *payload) {
    auto &host = *static_cast<Host *>(opaque);
    const auto &message = *static_cast<const modsecurity::RuleMessage *>(payload);
    ++host.count;
    std::cout << "callback id=" << message.m_rule.m_ruleId
              << " phase=" << message.getPhase()
              << " same_tx=" << (&message.m_transaction == host.tx)
              << " msg=" << std::quoted(message.m_message) << '\n';
}
int main() {
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(callback, modsecurity::RuleMessageLogProperty);
    std::cout << "runtime=" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri("verification/ordinary-host-observation/fruit.conf");
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
    for (const auto *method : {"GET", "POST", "GET"}) {
        Host host;
        modsecurity::Transaction tx(&engine, &rules, &host);
        host.tx = &tx;
        std::cout << "transaction method=" << method << " uri=/apple\n";
        if (tx.processConnection("127.0.0.1", 10000, "127.0.0.1", 80) != 1 ||
            tx.processURI("/apple", method, "1.1") != 1) return 2;
        const int headers = tx.processRequestHeaders();
        std::cout << "phase=1 result=" << headers << '\n';
        const int body = tx.processRequestBody();
        std::cout << "phase=2 result=" << body << '\n';
        const int logging = tx.processLogging();
        std::cout << "phase=5 result=" << logging << '\n';
        for (const auto &message : tx.m_rulesMessages) {
            std::cout << "retained id=" << message.m_rule.m_ruleId
                      << " phase=" << message.getPhase()
                      << " same_tx=" << (&message.m_transaction == &tx)
                      << " msg=" << std::quoted(message.m_message) << '\n';
        }
        modsecurity::ModSecurityIntervention iv;
        modsecurity::intervention::clean(&iv);
        const bool active = tx.intervention(&iv);
        std::cout << "counts callback=" << host.count << " retained=" << tx.m_rulesMessages.size()
                  << " intervention=" << active << " status=" << iv.status << '\n';
        modsecurity::intervention::free(&iv);
        if (headers != 1 || body != 1 || logging != 1 || active) return 3;
    }
}
