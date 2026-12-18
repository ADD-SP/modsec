// Offline public API probe; only private synthetic destinations and transactions.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream input(argv[1]);
    std::string config((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << engine.whoAmI() << "\n";
    int loaded = rules.load(config.c_str(), "synthetic-garden");
    std::cout << "LOAD " << loaded << "\nDIAGNOSTIC " << rules.getParserError() << "\n";
    if (loaded < 0) return 3;
    for (const char *id : {"apple", "pear"}) {
        modsecurity::Transaction tx(&engine, &rules, id, nullptr);
        std::cout << "TX " << id << " connection=" << tx.processConnection("192.0.2.1",1234,"192.0.2.2",80)
                  << " uri=" << tx.processURI("/garden", "GET", "1.1");
        tx.addRequestHeader("Host", "basket.invalid");
        tx.setRequestHostName("basket.invalid");
        std::cout << " headers=" << tx.processRequestHeaders();
        tx.appendRequestBody((const unsigned char*)"apple\r\npear", 11);
        std::cout << " request_body=" << tx.processRequestBody();
        tx.addResponseHeader("Content-Type", "text/plain");
        std::cout << " response_headers=" << tx.processResponseHeaders(200,"1.1");
        tx.appendResponseBody((const unsigned char*)"plum\nfig",8);
        std::cout << " response_body=" << tx.processResponseBody()
                  << " logging=" << tx.processLogging() << "\n";
    }
}
