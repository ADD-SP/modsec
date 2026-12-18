#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
void log_callback(void *, const void *data) {
    const auto *message = static_cast<const modsecurity::RuleMessage *>(data);
    std::cout << "message=" << message->m_data << '\n';
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream file(argv[1]);
    if (!file) return 3;
    std::ostringstream input; input << file.rdbuf();
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(log_callback, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    const int loaded = rules.load(input.str().c_str(), "tx-destination");
    std::cout << "load=" << loaded << '\n';
    if (loaded < 0) { std::cout << rules.m_parserError.str(); return 0; }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    std::cout << "connection=" << tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80) << '\n';
    std::cout << "uri=" << tx.processURI("/fruit", "GET", "1.1") << '\n';
    tx.addRequestHeader("X-Label", argv[2]);
    tx.addRequestHeader("Cookie", argv[2]);
    const int headers = tx.processRequestHeaders();
    std::cout << "headers=" << headers << '\n';
    const int body = tx.processRequestBody();
    std::cout << "body=" << body << '\n';
    modsecurity::ModSecurityIntervention intervention{};
    bool hit = tx.intervention(&intervention);
    std::cout << "intervention=" << hit << ":" << intervention.status << '\n';
    if (intervention.url) free(intervention.url);
    if (intervention.log) free(intervention.log);
}
