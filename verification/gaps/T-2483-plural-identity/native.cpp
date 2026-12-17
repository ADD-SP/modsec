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
        for (int n = 0; n < 4; ++n) {
            std::cout << "TRANSACTION " << n << '\n';
            Transaction tx(&engine, &rules, nullptr);
            tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
            tx.processURI(n == 1 ? "/fruit?quince=lychee" : n == 2 ? "/fruit" : "/fruit?quince=pear", "GET", "1.1");
            if (n != 2) {
                tx.addRequestHeader("X-Fruit", n == 1 ? "lychee" : "persimmon");
                tx.addRequestHeader("X-Other", "pomelo");
                tx.addRequestHeader("X-Fruit", "kumquat");
                tx.addRequestHeader("X-Fruit", n == 1 ? "lychee" : "persimmon");
            }
            std::cout << "PHASE1 " << tx.processRequestHeaders() << '\n';
            for (const char* key : {"picked", "name", "value", "tail"}) {
                auto v = tx.m_collections.m_tx_collection->resolveFirst(key);
                std::cout << "TX " << key << '=' << (v ? *v : "<absent>") << '\n';
            }
            std::cout << "PHASE5 " << tx.processLogging() << '\n';
            ModSecurityIntervention intervention{};
            std::cout << "INTERVENTION " << tx.intervention(&intervention) << '\n';
        }
    }
}
