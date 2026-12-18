#include <fstream>
#include <iostream>
#include <iterator>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
std::string escaped(const std::string &s) {
    std::string result;
    for (char c : s) {
        if (c == '\n') result += "\\n";
        else if (c == '\r') result += "\\r";
        else result += c;
    }
    return result;
}
int main(int argc, char **argv) {
    if (argc != 5) return 2;
    std::ifstream file(argv[1]);
    std::string rules((std::istreambuf_iterator<char>(file)), {});
    std::ifstream input(argv[3]);
    std::string body((std::istreambuf_iterator<char>(input)), {});
    if (!file || !input) return 3;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb([](void *, const void *data) {
        std::cout << "CALLBACK " << escaped(static_cast<const modsecurity::RuleMessage *>(data)->m_message) << '\n';
    }, modsecurity::RuleMessageLogProperty);
    std::cout << "VERSION " << engine.whoAmI() << '\n';
    modsecurity::RulesSet set;
    int loaded = set.load(rules.c_str());
    std::cout << "LOAD " << loaded << '\n';
    if (loaded < 0) { std::cerr << set.getParserError(); return 4; }
    modsecurity::Transaction tx(&engine, &set, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/fruit?apple=query", "POST", "1.1");
    tx.addRequestHeader("Content-Type", argv[2]);
    auto result = tx.processRequestHeaders();
    std::cout << "PHASE 1 " << result << '\n';
    tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
    result = tx.processRequestBody();
    std::cout << "PHASE 2 " << result << '\n';
    tx.addResponseHeader("Content-Type", "text/plain");
    result = tx.processResponseHeaders(200, "HTTP/1.1");
    std::cout << "PHASE 3 " << result << '\n';
    tx.appendResponseBody(reinterpret_cast<const unsigned char *>("pear"), 4);
    result = tx.processResponseBody();
    std::cout << "PHASE 4 " << result << '\n';
    result = tx.processLogging();
    std::cout << "PHASE 5 " << result << '\n';
    modsecurity::ModSecurityIntervention intervention{};
    intervention.status = 200;
    bool intervened = tx.intervention(&intervention);
    std::cout << "INTERVENTION " << intervened << " status=" << intervention.status << " disruptive=" << intervention.disruptive << '\n';
    for (const auto &message : tx.m_rulesMessages) std::cout << "MESSAGE " << escaped(message.m_message) << '\n';
    std::cout << "END " << argv[4] << '\n';
}
