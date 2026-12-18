#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
void delivered(void *, const void *p) {
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(p);
    std::cout << "D|" << m.m_message << "|" << m.m_data << '\n';
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    if (engine.whoAmI().find("3.0.17") == std::string::npos) return 6;
    engine.setServerLogCb(delivered, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.loadFromUri(argv[1]) < 0) { std::cerr << rules.getParserError(); return 3; }
    std::cout << "LOAD\n";
    std::ifstream input(argv[2]);
    std::string row;
    int index = 0;
    while (std::getline(input, row)) {
        std::cout << "T|" << index++ << '\n';
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/garden", "GET", "1.1");
        tx.addRequestHeader("X-Garden", "request-pear");
        tx.addResponseHeader("Content-Type", "text/plain");
        std::istringstream fields(row);
        std::string field;
        while (std::getline(fields, field, '\t')) {
            auto colon = field.find(':');
            if (colon == std::string::npos) continue;
            tx.addResponseHeader(field.substr(0, colon), field.substr(colon + 1));
        }
        if (tx.processRequestHeaders() != 1 || tx.processRequestBody() != 1 ||
            tx.processResponseHeaders(200, "HTTP/1.1") != 1) return 4;
        const unsigned char body[] = "garden pear";
        tx.appendResponseBody(body, sizeof(body) - 1);
        if (tx.processResponseBody() != 1 || tx.processLogging() != 1) return 5;
        for (const auto &m : tx.m_rulesMessages)
            std::cout << "R|" << m.m_message << "|" << m.m_data << '\n';
    }
}
