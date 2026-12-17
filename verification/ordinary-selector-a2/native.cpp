#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "VERSION " << engine.whoAmI() << '\n';
    if (rules.loadFromUri(argv[1]) < 0) {
        std::cerr << rules.getParserError() << '\n';
        return 3;
    }
    for (int i = 0; i < 3; ++i) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        const char *uri = i == 0 ? "/basket?fruit=Pear&fruit=Plum&extra=Plum" :
            (i == 1 ? "/basket?fruit=Stone&extra=" : "/basket");
        const char *method = i == 0 ? "Pear" : "POST";
        const std::string body = i == 0 ? "fruit=Pear&fruit=Plum" :
            (i == 1 ? "fruit=Stone" : "");
        std::cout << "CASE " << i << " URI " << tx.processURI(uri, method, "1.1") << '\n';
        tx.addRequestHeader("Content-Type", "application/x-www-form-urlencoded");
        if (i != 2) {
            tx.addRequestHeader("Orchard", "Pear");
            tx.addRequestHeader("Basket", "Plum");
            tx.addRequestHeader("Orchard", "Plum");
        }
        std::cout << "HEADERS " << tx.processRequestHeaders() << '\n';
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
        std::cout << "BODY " << tx.processRequestBody() << '\n';
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << "SEM " << i << '|' << m.m_rule.m_ruleId << '|' << m.m_message << '|' << m.m_data << '\n';
        }
    }
}
