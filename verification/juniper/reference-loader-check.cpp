// Batch loader probe using only the public ModSecurity 3.0.17 API.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>

#include <iostream>

int main(int argc, char **argv) {
    if (argc < 2) {
        std::cerr << "usage: reference-loader-check RULES...\n";
        return 2;
    }
    modsecurity::ModSecurity engine;
    unsigned accepted = 0;
    unsigned rejected = 0;
    for (int i = 1; i < argc; ++i) {
        modsecurity::RulesSet rules;
        const bool loaded = rules.loadFromUri(argv[i]) >= 0;
        accepted += loaded;
        rejected += !loaded;
        std::cout << argv[i] << '\t' << (loaded ? "accepted" : "rejected") << '\n';
    }
    std::cerr << "accepted=" << accepted << " rejected=" << rejected
              << " total=" << accepted + rejected << '\n';
    return 0;
}
