#include <fstream>
#include <iostream>
#include <sstream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
static void callback(void *, const void *p) {
    auto &m = *static_cast<const modsecurity::RuleMessage *>(p);
    std::cout << "callback\t" << m.m_message << "\t" << m.m_data << "\n";
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << "\n";
    engine.setServerLogCb(callback, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    if (rules.loadFromUri(argv[1]) < 0) { std::cout << "rejected\n"; return 0; }
    std::cout << "accepted\n";
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    std::cout << "uri\t" << tx.processURI(argv[2], "GET", "1.1") << "\n";
    int h = tx.processRequestHeaders();
    int b = tx.processRequestBody();
    std::cout << "phases\t" << h << "\t" << b << "\n";
    for (auto &m : tx.m_rulesMessages)
        std::cout << "retained\t" << m.m_message << "\t" << m.m_data << "\n";
}
