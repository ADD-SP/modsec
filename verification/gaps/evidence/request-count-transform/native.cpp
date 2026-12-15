#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>
#include <string>

int main(int argc, char **argv) {
    if (argc != 3) {
        std::cerr << "usage: native <operator> <fruit|empty>\n";
        return 2;
    }
    const std::string source =
        "SecRuleEngine On\nSecRule &REQUEST_HEADERS_NAMES \"" +
        std::string(argv[1]) +
        "\" \"id:90001,phase:1,deny,status:451,t:length\"\n";
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    if (rules.load(source.c_str()) < 0) {
        std::cerr << "load_error=" << rules.getParserError() << '\n';
        return 3;
    }
    modsecurity::Transaction transaction(&engine, &rules, nullptr);
    transaction.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    transaction.processURI("/fruit", "GET", "HTTP/1.1");
    if (std::string(argv[2]) == "fruit") {
        transaction.addRequestHeader("X-Fruit-One", "pear");
        transaction.addRequestHeader("X-Fruit-Two", "plum");
    } else if (std::string(argv[2]) != "empty") {
        std::cerr << "invalid fixture\n";
        return 2;
    }
    const int headers_rc = transaction.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention{};
    const int hit = transaction.intervention(&intervention);
    std::cout << "load=1 headers_rc=" << headers_rc << " hit=" << hit
              << " status=" << intervention.status << '\n';
}
