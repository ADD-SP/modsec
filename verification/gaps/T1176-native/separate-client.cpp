// Benign offline retained-metadata observation using unchanged public v3.0.17.
#include <iostream>
#include <iomanip>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
static void field(const char *name, const std::string &v) {
    std::cout << name << "=" << std::quoted(v) << " bytes=" << v.size() << " hex=";
    for (unsigned char c : v) std::cout << std::hex << std::setw(2) << std::setfill('0') << unsigned(c);
    std::cout << std::dec << "\n";
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "runtime=" << engine.whoAmI() << "\ninput=" << argv[1] << "\n";
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << " error=" << rules.getParserError() << "\n";
    if (loaded != 4) return 3;
    struct Case { const char *name; const char *method; const char *fruit; };
    const Case cases[] = {{"matching-apple", "GET", "apple"}, {"fresh-pear", "GET", "pear"},
        {"literal", "POST", "apple"}, {"absent-member", "PUT", nullptr},
        {"nonmatch", "PATCH", "apple"}};
    for (const auto &c : cases) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "CASE " << c.name << " method=" << c.method << " uri=/other fruit="
            << (c.fruit ? c.fruit : "<absent>") << "\n";
        std::cout << "connection=" << tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80) << "\n";
        std::cout << "uri=" << tx.processURI("/other", c.method, "HTTP/1.1") << "\n";
        std::cout << "request_headers=" << tx.processRequestHeaders() << "\n";
        std::cout << "request_body=" << tx.processRequestBody() << "\n";
        if (c.fruit) std::cout << "attach_response_header=" << tx.addResponseHeader(std::string("X-Fruit"), std::string(c.fruit)) << "\n";
        std::cout << "before_phase3_messages=" << tx.m_rulesMessages.size() << "\n";
        std::cout << "response_headers=" << tx.processResponseHeaders(200, "HTTP/1.1") << "\n";
        std::cout << "retained_count=" << tx.m_rulesMessages.size() << "\n";
        size_t index = 0;
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << "record=" << index++ << " id=" << m.m_rule.m_ruleId << " phase=" << m.getPhase() << "\n";
            field("msg", m.m_message); field("logdata", m.m_data);
            std::cout << "tag_count=" << m.m_tags.size() << "\n";
            for (const auto &t : m.m_tags) field("tag", t);
        }
    }
}
