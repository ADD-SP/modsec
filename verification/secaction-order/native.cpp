// Public API only: destinations are printed as inert bytes, never fetched.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <cstdlib>
#include <iostream>
#include <string>
static std::string hex(const char *p) {
    std::string out;
    if (p) for (unsigned char c : std::string(p)) {
        out += "0123456789abcdef"[c >> 4];
        out += "0123456789abcdef"[c & 15];
    }
    return out;
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "version\t" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load\t" << (loaded >= 0) << '\n';
    if (loaded < 0) { std::cout << rules.getParserError(); return 0; }
    for (int fresh = 0; fresh < 2; ++fresh) {
    std::cout << "transaction\t" << fresh << "\n";
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    auto stage = [&](const char *name, int result) {
        modsecurity::ModSecurityIntervention it{};
        it.status = 200;
        bool intervention = tx.intervention(&it);
        std::cout << "stage\t" << name << "\t" << result << "\t"
                  << intervention << "\t" << it.status << "\t" << it.disruptive
                  << "\t" << hex(it.url) << "\n";
        free(it.url); free(it.log);
    };
    stage("connection", tx.processConnection("127.0.0.1", 12000, "127.0.0.1", 80));
    stage("uri", tx.processURI("/fruit?apple=red&pear=green", "POST", "1.1"));
    tx.addRequestHeader("Content-Type", "application/x-www-form-urlencoded");
    tx.addRequestHeader("X-Apple", "red");
    tx.addRequestHeader("X-Pear", "green");
    tx.addRequestHeader("apple", "red");
    tx.addRequestHeader("Cookie", "apple=red; pear=green");
    stage("request_headers", tx.processRequestHeaders());
    const std::string body = "apple=red&pear=green";
    tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
    stage("request_body", tx.processRequestBody());
    tx.addResponseHeader("Content-Type", "text/plain");
    stage("response_headers", tx.processResponseHeaders(200, "HTTP/1.1"));
    const std::string response = "fruit";
    tx.appendResponseBody(reinterpret_cast<const unsigned char *>(response.data()), response.size());
    stage("response_body", tx.processResponseBody());
    stage("logging", tx.processLogging());
    for (const auto &m : tx.m_rulesMessages) {
        std::cout << "message\t" << m.m_rule.m_ruleId << "\t" << m.m_message << "\n";
    }
    }
}
