#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
void record(const char *channel, const modsecurity::RuleMessage &m) {
    std::cout << channel << "|" << m.m_rule.m_ruleId << "|" << m.m_message << "|" << m.m_data << "|";
    bool first = true;
    for (const auto &tag : m.m_tags) {
        if (!first) std::cout << ",";
        first = false;
        std::cout << tag;
    }
    std::cout << '\n';
}
void delivered(void *, const void *p) {
    record("D", *static_cast<const modsecurity::RuleMessage *>(p));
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
        std::istringstream columns(row);
        std::string mode, label, remaining;
        std::getline(columns, mode, '\t');
        std::getline(columns, label, '\t');
        std::getline(columns, remaining);
        std::cout << "T|" << index++ << "|" << mode << "|" << label << '\n';
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/garden", "GET", "1.1");
        tx.addRequestHeader("X-Garden", "request-pear");
        auto attach = [&]() {
        tx.addResponseHeader("Content-Type", "text/plain");
        std::istringstream fields(remaining);
        std::string field;
        while (std::getline(fields, field, '\t')) {
            auto colon = field.find(':');
            if (colon == std::string::npos) continue;
            tx.addResponseHeader(field.substr(0, colon), field.substr(colon + 1));
        }
        };
        if (mode == "pre") attach();
        if (tx.processRequestHeaders() != 1) return 4;
        if (mode == "between") attach();
        if (tx.processRequestBody() != 1) return 4;
        if (mode == "late") attach();
        if (tx.processResponseHeaders(200, "HTTP/1.1") != 1) return 4;
        const unsigned char body[] = "garden pear";
        tx.appendResponseBody(body, sizeof(body) - 1);
        if (tx.processResponseBody() != 1 || tx.processLogging() != 1) return 5;
        for (const auto &m : tx.m_rulesMessages)
            record("R", m);
    }
}
