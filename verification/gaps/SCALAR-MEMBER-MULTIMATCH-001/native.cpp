#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <iterator>
void delivery(void *, const void *data) {
    const auto &m = *static_cast<const modsecurity::RuleMessage *>(data);
    std::cerr << "delivery|" << m.m_rule.m_ruleId << "|" << m.m_message << "|" << m.m_data << '\n';
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream file(argv[1]);
    const std::string source((std::istreambuf_iterator<char>(file)), {});
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    engine.setServerLogCb(delivery, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.load(source.c_str(), "scalar-fruit") < 0) {
        std::cerr << rules.getParserError() << '\n'; return 1;
    }
    std::ifstream inputs(argv[2]);
    std::string uri;
    while (std::getline(inputs, uri)) {
        std::cerr << "uri=" << uri << '\n';
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI(uri.c_str(), "GET", "1.1");
        const int result = tx.processRequestHeaders();
        std::cout << uri << " result=" << result << '\n';
        modsecurity::ModSecurityIntervention intervention{};
        std::cout << "later=" << tx.processRequestBody() << ","
                  << tx.processResponseHeaders(200, "HTTP/1.1") << ","
                  << tx.processResponseBody() << "," << tx.processLogging()
                  << " intervention=" << tx.intervention(&intervention) << '\n';
        for (const auto &m : tx.m_rulesMessages)
            std::cout << m.m_rule.m_ruleId << "|" << m.m_message << "|" << m.m_data << '\n';
    }
}
