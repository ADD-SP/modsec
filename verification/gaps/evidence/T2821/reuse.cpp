// Local pristine-v3.0.17 public API reuse check; no instrumentation.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream file(argv[1]);
    if (!file) return 2;
    std::string source((std::istreambuf_iterator<char>(file)), {});
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << engine.whoAmI() << '\n';
    int loaded = rules.load(source.c_str(), "ordinary.conf");
    std::cout << "load=" << loaded << " error=" << rules.getParserError() << '\n';
    if (loaded < 0) return 1;
    for (const char *method : {"POST", "GET", "GET", "POST"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "method=" << method << '\n';
        auto stage = [&](const char *name, int result, bool poll = true) {
            modsecurity::ModSecurityIntervention intervention{};
            intervention.status = 200;
            bool active = poll && tx.intervention(&intervention);
            std::cout << name << " returned=" << result << " active=" << active
                      << " status=" << (active ? intervention.status : 0)
                      << " url=" << (intervention.url ? intervention.url : "") << '\n';
            free(intervention.url);
            free(intervention.log);
        };
        stage("connection", tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80));
        stage("uri", tx.processURI("/ordinary", method, "1.1"));
        stage("request_headers", tx.processRequestHeaders());
        stage("request_body", tx.processRequestBody());
        stage("response_headers", tx.processResponseHeaders(200, "HTTP/1.1"));
        stage("response_body", tx.processResponseBody());
        stage("logging", tx.processLogging(), false);
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << "message phase=" << m.getPhase() << " id=" << m.m_rule.m_ruleId
                      << " disruptive=" << m.m_isDisruptive << " text=" << m.m_message
                      << " data=" << m.m_data << '\n';
        }
    }
}
