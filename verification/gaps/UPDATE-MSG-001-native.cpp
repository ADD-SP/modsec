#include <fstream>
#include <iostream>
#include <iterator>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream input(argv[1]);
    const std::string rules((std::istreambuf_iterator<char>(input)), {});
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules_set;
    std::cout << "load=" << rules_set.load(rules.c_str())
              << " error=" << rules_set.getParserError() << '\n';
    modsecurity::Transaction transaction(&engine, &rules_set, nullptr);
    transaction.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    transaction.processURI("/orchard/quince", "HEAD", "1.1");
    transaction.addRequestHeader("Host", "orchard.invalid");
    transaction.processRequestHeaders();
    for (const auto &message : transaction.m_rulesMessages)
        std::cout << "message=" << message.m_message << " data=" << message.m_data << '\n';
}
