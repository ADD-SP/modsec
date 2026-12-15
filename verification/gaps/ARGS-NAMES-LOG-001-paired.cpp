#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

using namespace modsecurity;

static void log_callback(void *, const void *message) {
    std::cout << static_cast<const char *>(message) << '\n';
}

static void run(ModSecurity &engine, RulesSet &rules, const char *label,
                const char *uri) {
    std::cout << "CASE " << label << " URI " << uri << '\n';
    Transaction tx(&engine, &rules, label, nullptr);
    tx.processURI(uri, "GET", "HTTP/1.1");
    std::cout << "P1 " << tx.processRequestHeaders() << '\n';
    std::cout << "P2 " << tx.processRequestBody() << '\n';
    std::cout << "P3 " << tx.processResponseHeaders(200, "HTTP/1.1") << '\n';
    std::cout << "P4 " << tx.processResponseBody() << '\n';
    std::cout << "P5 " << tx.processLogging() << '\n';
}

int main(int argc, char **argv) {
    if (argc != 2) {
        std::cerr << "usage: paired <shared-rules-file>\n";
        return 2;
    }
    std::ifstream input(argv[1], std::ios::binary);
    if (!input) {
        std::cerr << "could not open shared rules file\n";
        return 2;
    }
    const std::string config((std::istreambuf_iterator<char>(input)), {});

    ModSecurity engine;
    engine.setServerLogCb(log_callback, TextLogProperty);
    RulesSet rules;
    std::cout << "LOAD " << rules.load(config.c_str()) << '\n';
    run(engine, rules, "single", "/fruit?fruit=apple");
    run(engine, rules, "repeated", "/fruit?fruit=apple&fruit=pear");
    run(engine, rules, "absent", "/fruit");
}
