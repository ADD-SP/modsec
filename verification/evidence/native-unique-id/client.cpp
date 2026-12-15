#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <memory>
#include <string>
#include <iomanip>

// Deliberately discard all native server-log callback output; no real log sink.
static void discard(void *, const void *) {}
static void dump(const char *mode, const char *fruit, const char *step,
                 const modsecurity::Transaction &tx) {
    std::cout << "DUMP mode=" << mode << " tx=" << fruit << " step=" << step
              << " id=" << std::quoted(tx.m_id)
              << " messages=" << tx.m_rulesMessages.size() << "\n";
    for (const auto &rm : tx.m_rulesMessages) {
        std::cout << "MESSAGE tx=" << fruit << " rule=" << rm.m_rule.m_ruleId
                  << " phase=" << rm.getPhase()
                  << " same_transaction=" << (&rm.m_transaction == &tx)
                  << " msg=" << std::quoted(rm.m_message)
                  << " data=" << std::quoted(rm.m_data)
                  << " retained_error_text=" << std::quoted(rm.errorLog()) << "\n";
    }
}
int main(int argc, char **argv) {
    if (argc != 2 && argc != 3) return 2;
    bool connection = argc == 2;
    std::cout << "INPUT connection=" << connection << " addresses=empty ports=0\n";
    modsecurity::ModSecurity ms;
    ms.setServerLogCb(discard);
    std::cout << "VERSION " << ms.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "LOAD " << loaded << " error=" << std::quoted(rules.getParserError()) << "\n";
    if (loaded < 0) return 3;
    for (const std::string mode : {"omitted", "empty", "supplied"}) {
        auto make = [&](const char *label) {
            if (mode == "omitted")
                return std::make_unique<modsecurity::Transaction>(&ms, &rules, nullptr);
            return std::make_unique<modsecurity::Transaction>(
                &ms, &rules, mode == "empty" ? "" : label, nullptr);
        };
        auto apple = make("apple");
        auto pear = make("pear");
        dump(mode.c_str(), "apple", "created", *apple);
        dump(mode.c_str(), "pear", "created", *pear);
        if (connection) {
            // In-memory metadata only: empty addresses, no sockets or identities.
            std::cout << "RETURN mode=" << mode << " tx=apple connection="
                      << apple->processConnection("", 0, "", 0) << "\n";
            std::cout << "RETURN mode=" << mode << " tx=pear connection="
                      << pear->processConnection("", 0, "", 0) << "\n";
        }
        // URI, method, HTTP version, in that exact order.
        std::cout << "RETURN mode=" << mode << " tx=apple uri="
                  << apple->processURI("/apple", "GET", "1.1") << "\n";
        std::cout << "RETURN mode=" << mode << " tx=pear uri="
                  << pear->processURI("/pear", "GET", "1.1") << "\n";
        std::cout << "RETURN mode=" << mode << " tx=apple headers="
                  << apple->processRequestHeaders() << "\n";
        dump(mode.c_str(), "apple", "after-apple-p1", *apple);
        std::cout << "RETURN mode=" << mode << " tx=pear headers="
                  << pear->processRequestHeaders() << "\n";
        dump(mode.c_str(), "pear", "after-pear-p1", *pear);
        dump(mode.c_str(), "apple", "after-pear-p1-retained", *apple);
        std::cout << "RETURN mode=" << mode << " tx=pear body="
                  << pear->processRequestBody() << "\n";
        dump(mode.c_str(), "pear", "after-pear-p2", *pear);
        std::cout << "RETURN mode=" << mode << " tx=apple body="
                  << apple->processRequestBody() << "\n";
        dump(mode.c_str(), "apple", "after-apple-p2", *apple);
        dump(mode.c_str(), "pear", "after-apple-p2-retained", *pear);
    }
}

