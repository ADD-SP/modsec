#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>

int main(int argc, char** argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << "\n";
    if (loaded < 0) return 3;
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/fruit?other=plum&fruit=apple", "GET", "HTTP/1.1");
    tx.addRequestHeader("Host", "localhost");
    tx.processRequestHeaders();
    for (const auto& message : tx.m_rulesMessages) {
        std::cout << "rule=" << message.m_rule.getLineNumber() << ";msg=" << message.m_message
                  << ";data=" << message.m_data << "\n";
    }
}
