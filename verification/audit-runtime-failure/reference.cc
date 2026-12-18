// Verification-only: inert requests and exclusively owned temporary destinations.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <sstream>
int main(int argc, char **argv) {
    if (argc != 4) return 2;
    std::ifstream input(argv[1]);
    std::string config((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << engine.whoAmI() << "\n";
    int load = rules.load(config.c_str(), "synthetic-garden");
    std::cout << "LOAD " << load << "\nDIAGNOSTIC " << rules.getParserError() << "\n";
    if (load < 0) return 3;
    for (const char *id : {"apple", "pear"}) {
        modsecurity::Transaction tx(&engine, &rules, id, nullptr);
        std::cout << "TX " << id << " connection=" << tx.processConnection("192.0.2.1", 1234, "192.0.2.2", 80)
                  << " uri=" << tx.processURI("/garden", "GET", "1.1")
                  << " headers=" << tx.processRequestHeaders() << " logging=" << tx.processLogging() << "\n";
        if (std::string(argv[3]) == "repeat" && std::string(id) == "apple") {
            std::cout << "REPEAT " << tx.processLogging() << "\n";
        }
    }
    for (const auto &entry : std::filesystem::recursive_directory_iterator(argv[2])) {
        std::cout << "ENTRY " << entry.path().lexically_relative(argv[2]).string()
                  << (entry.is_directory() ? " directory" : " file") << "\n";
        if (entry.is_regular_file()) std::cout << "BYTES " << entry.file_size() << "\n";
    }
}
