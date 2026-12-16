#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>

using namespace modsecurity;

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    ModSecurity engine;
    RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << " error=" << rules.getParserError() << '\n';
    if (loaded < 0) return 3;

    Transaction transaction(&engine, &rules, nullptr);
    transaction.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    transaction.processURI("/", "GET", "1.1");
    transaction.addRequestHeader("Host", "localhost");
    int phase = transaction.processRequestHeaders();
    ModSecurityIntervention intervention{};
    bool intervened = transaction.intervention(&intervention);
    std::cout << "phase=" << phase << " intervention=" << intervened
              << " status=" << intervention.status << '\n';
}
