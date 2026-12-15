#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>

// Offline public-API probe for REQUEST_BODY_LENGTH phase visibility.
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.load(argv[1]);
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) return 1;
    const std::string mode(argv[2]);
    modsecurity::Transaction tx(&engine, &rules, "phase-length-probe", nullptr);
    tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    tx.processURI("/", "POST", "1.1");
    tx.addRequestHeader("Host", "localhost");
    tx.addRequestHeader("Content-Type", "text/plain");
    if (mode == "zero") tx.addRequestHeader("Content-Length", "0");
    if (mode == "four") tx.addRequestHeader("Content-Length", "4");
    std::cout << "headers=" << tx.processRequestHeaders() << '\n';
    if (mode == "four") {
        const std::string body("pear");
        std::cout << "append=" << tx.appendRequestBody(
            reinterpret_cast<const unsigned char *>(body.data()), body.size()) << '\n';
    }
    std::cout << "body=" << tx.processRequestBody() << '\n';
    modsecurity::ModSecurityIntervention intervention{};
    const bool intercepted = tx.intervention(&intervention);
    std::cout << "intervention=" << intercepted << " status=" << intervention.status
              << " bodylen=" << tx.getRequestBodyLength() << '\n';
}
