#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <sstream>

// Temporary local public-API probe, never linked to the Rust engine.
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream input(argv[1]);
    if (!input) return 2;
    std::stringstream source;
    source << input.rdbuf();
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    int loaded = rules.load(source.str().c_str());
    std::cout << "load=" << loaded << " error=" << rules.getParserError() << "\n";
    if (loaded < 0) return 0;
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 123, "127.0.0.1", 80);
    tx.processURI("/match-this", "GET", "1.1");
    tx.addRequestHeader("Host", "localhost");
    tx.processRequestHeaders();
    tx.processRequestBody();
    modsecurity::ModSecurityIntervention intervention{};
    intervention.status = 200;
    tx.intervention(&intervention);
    std::cout << "status=" << intervention.status
              << " disruptive=" << intervention.disruptive << "\n";
}
