#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
static void log_message(void *, const void *message) {
    std::cout << "log " << static_cast<const char *>(message) << '\n';
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(log_message, modsecurity::TextLogProperty);
    std::cout << "version " << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load " << loaded << '\n';
    if (loaded < 0) { std::cout << rules.getParserError(); return 1; }
    for (const char *method : {"POST", "GET", "POST"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "uri " << tx.processURI("/garden", method, "1.1") << '\n';
        const int headers = tx.processRequestHeaders();
        std::cout << "headers " << headers << '\n';
        std::cout << "logging " << tx.processLogging() << '\n';
    }
}
