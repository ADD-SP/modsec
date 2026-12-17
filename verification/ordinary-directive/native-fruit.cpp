// Ordinary local pass/log observations through unmodified public APIs.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <string>
static void log_message(void *, const void *message) {
    std::cout << "log=" << static_cast<const char *>(message) << '\n';
}
int main(int argc, char **argv) {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    engine.setServerLogCb(log_message);
    for (int i=1; i<argc; ++i) {
        modsecurity::RulesSet rules;
        int loaded = rules.loadFromUri(argv[i]);
        std::cout << "fixture=" << argv[i] << " load=" << loaded << '\n';
        if (loaded < 0) return 1;
        for (const char *fruit : {"MANGO", "plum", "mango"}) {
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
            tx.processURI("/fruit", "GET", "HTTP/1.1");
            tx.addRequestHeader("X-Fruit", fruit);
            std::cout << "fruit=" << fruit << '\n';
            std::cout << "headers-return=" << tx.processRequestHeaders() << '\n';
            modsecurity::ModSecurityIntervention intervention{};
            std::cout << "intervention=" << tx.intervention(&intervention) << '\n';
        }
    }
}
