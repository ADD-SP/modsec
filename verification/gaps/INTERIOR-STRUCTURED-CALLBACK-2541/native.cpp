#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <iterator>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream file(argv[1]);
    const std::string source((std::istreambuf_iterator<char>(file)), {});
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    if (std::string(argv[2]) == "structured") engine.setServerLogCb([](void *, const void *p) {
        const auto &m = *static_cast<const modsecurity::RuleMessage *>(p);
        std::cout << "callback|" << m.m_rule.m_ruleId << "|" << m.m_message << "|" << m.m_data << '\n';
    }, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.load(source.c_str(), "interior-fruit") < 0) {
        std::cerr << rules.getParserError() << '\n'; return 1;
    }
    for (const char *uri : {"/fruit?fruit=Pear&gate=open", "/fruit?fruit=Pear&gate=closed",
         "/fruit?fruit=pear&gate=open", "/fruit?fruit=pear&gate=closed",
         "/fruit?fruit=Pear&fruit=pear&gate=open", "/fruit?fruit=Pear&fruit=pear&gate=closed",
         "/fruit?fruit=Plum&gate=open", "/fruit?fruit=Pear&gate=open"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI(uri, "GET", "1.1");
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
