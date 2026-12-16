#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <cstdlib>
#include <iomanip>
#include <iostream>
#include <string>
using namespace modsecurity;
struct Case { const char* name; const char* uri; bool form; const char* body; };
static void snapshot(Transaction& tx, int phase) {
    std::cout << "SNAPSHOT after=" << phase << " retained=" << tx.m_rulesMessages.size() << '\n';
    for (const auto& m : tx.m_rulesMessages) {
        std::cout << "MESSAGE id=" << m.m_rule.m_ruleId << " phase=" << m.getPhase()
            << " message=" << std::quoted(m.m_message) << " data=" << std::quoted(m.m_data) << '\n';
    }
    ModSecurityIntervention it{};
    bool active = tx.intervention(&it);
    std::cout << "INTERVENTION active=" << active << " status=" << it.status << " disruptive=" << it.disruptive << '\n';
    free(it.url); free(it.log);
}
int main(int argc, char** argv) {
    if (argc != 2) return 2;
    ModSecurity ms;
    std::cout << "VERSION " << ms.whoAmI() << "\nCONFIG " << argv[1] << '\n';
    RulesSet rs;
    int loaded = rs.loadFromUri(argv[1]);
    std::cout << "LOAD " << loaded << '\n';
    if (loaded < 0) { std::cerr << rs.m_parserError.str(); return 1; }
    const Case cases[] = {
        {"no-query", "/fruit", false, ""},
        {"one", "/fruit?plum=1", false, ""},
        {"several", "/fruit?plum=1&pear=2", false, ""},
        {"swapped", "/fruit?pear=2&plum=1", false, ""},
        {"duplicate", "/fruit?plum=1&plum=2", false, ""},
        {"ordered-duplicate", "/fruit?pear=1&plum=2&pear=3", false, ""},
        {"no-body-form-control", "/fruit", true, ""},
        {"form-only", "/fruit", true, "apple=1&melon=2"},
        {"query-plus-form", "/fruit?pear=1", true, "apple=1&melon=2"}
    };
    for (const auto& c : cases) {
        Transaction tx(&ms, &rs, c.name, nullptr);
        std::string body(c.body);
        std::cout << "BEGIN " << c.name << " method=POST uri=" << std::quoted(c.uri)
            << " version=HTTP/1.1 body_bytes=" << body.size() << " body=" << std::quoted(body) << '\n';
        std::cout << "URI return=" << tx.processURI(c.uri, "POST", "HTTP/1.1") << '\n';
        // Header order is part of the fixture: Host, optional Content-Type, Content-Length.
        std::cout << "HEADER Host: fruit.invalid return=" << tx.addRequestHeader("Host", "fruit.invalid") << '\n';
        if (c.form) std::cout << "HEADER Content-Type: application/x-www-form-urlencoded return=" << tx.addRequestHeader("Content-Type", "application/x-www-form-urlencoded") << '\n';
        std::string length = std::to_string(body.size());
        std::cout << "HEADER Content-Length: " << length << " return=" << tx.addRequestHeader("Content-Length", length) << '\n';
        std::cout << "P1 return=" << tx.processRequestHeaders() << '\n'; snapshot(tx, 1);
        if (!body.empty()) std::cout << "APPEND return=" << tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()), body.size()) << '\n';
        std::cout << "P2 return=" << tx.processRequestBody() << '\n'; snapshot(tx, 2);
        std::cout << "P5 return=" << tx.processLogging() << '\n'; snapshot(tx, 5);
        std::cout << "END " << c.name << '\n';
    }
}
