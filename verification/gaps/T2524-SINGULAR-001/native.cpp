#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
using namespace modsecurity;
static void log(void*, const void* text) { std::cout << "LOG " << static_cast<const char*>(text) << '\n'; }
int main(int argc, char** argv) {
    ModSecurity engine;
    engine.setServerLogCb(log, TextLogProperty);
    std::cout << "VERSION " << engine.whoAmI() << '\n';
    for (int i = 1; i < argc; ++i) {
        RulesSet rules;
        std::cout << "CONFIG " << argv[i] << " LOAD " << rules.loadFromUri(argv[i]) << '\n';
        for (int n = 0; n < 5; ++n) {
            std::cout << "TRANSACTION " << n << '\n';
            Transaction tx(&engine, &rules, nullptr);
            tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
            tx.processURI(n == 1 ? "/garden?marigold=fern&nearby=cedar" : n == 2 ? "/garden?nearby=cedar" : n == 3 ? "/garden?marigold=&nearby=cedar" : "/garden?marigold=cedar&nearby=fern", "GET", "1.1");
            if (n != 2) {
                tx.addRequestHeader("X-Garden", n == 1 ? "fern" : n == 3 ? "" : "cedar");
                tx.addRequestHeader("X-Nearby", "cedar");
            }
            const int phase1 = tx.processRequestHeaders();
            std::cout << "PHASE1 " << phase1 << '\n';
            for (const char* key : {"name", "value", "tail"}) {
                auto v = tx.m_collections.m_tx_collection->resolveFirst(key);
                std::cout << "TX " << key << '=' << (v ? *v : "<absent>") << '\n';
            }
            const int phase2 = tx.processRequestBody();
            std::cout << "PHASE2 " << phase2 << '\n';
            const int phase5 = tx.processLogging();
            std::cout << "PHASE5 " << phase5 << '\n';
            ModSecurityIntervention intervention{};
            std::cout << "INTERVENTION " << tx.intervention(&intervention) << '\n';
        }
    }
}
