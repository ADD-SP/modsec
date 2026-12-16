#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_with_actions.h>
#include <iostream>
#include <iomanip>
#include <sstream>
#include <string>

static std::string hex(const std::string& s) {
    std::ostringstream o;
    for (unsigned char c : s) o << std::hex << std::setw(2) << std::setfill('0') << unsigned(c);
    return o.str();
}
static void snapshot(const char* tx, const char* stage, modsecurity::Transaction& t) {
    std::cout << "SNAP\t" << tx << '\t' << stage << '\t' << t.m_rulesMessages.size() << '\n';
    modsecurity::ModSecurityIntervention intervention;
    modsecurity::intervention::clean(&intervention);
    bool active = t.intervention(&intervention);
    std::cout << "INTERVENTION\t" << tx << '\t' << stage << '\t' << active
              << '\t' << intervention.status << '\t' << intervention.disruptive << '\n';
    modsecurity::intervention::free(&intervention);
    for (const auto& m : t.m_rulesMessages)
        std::cout << "MSG\t" << tx << '\t' << stage << '\t' << m.m_rule.m_ruleId
                  << '\t' << m.getPhase() << '\t' << hex(m.m_message)
                  << '\t' << hex(m.m_data) << '\n';
}
int main(int argc, char** argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "VERSION\t" << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "LOAD\t" << loaded << '\t' << hex(rules.getParserError()) << '\n';
    if (loaded < 0) return 1;
    for (const char* label : {"A", "B", "C"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "RET\t" << label << "\tconnection\t" << tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 8080) << '\n';
        std::cout << "RET\t" << label << "\turi\t" << tx.processURI("/fruit", "GET", "1.1") << '\n';
        if (std::string(label) != "B") {
            tx.addRequestHeader("X-Fruit", "apple");
            tx.addRequestHeader("x-Color", "green");
        } else tx.addRequestHeader("X-Pear", "pear");
        std::cout << "RET\t" << label << "\trequest_headers\t" << tx.processRequestHeaders() << '\n';
        snapshot(label, "p1", tx);
        std::cout << "RET\t" << label << "\trequest_body\t" << tx.processRequestBody() << '\n';
        if (std::string(label) != "B") {
            tx.addResponseHeader("X-color", "yellow");
            tx.addResponseHeader("X-FRUIT", "plum");
        } else tx.addResponseHeader("X-Pear", "pear");
        std::cout << "RET\t" << label << "\tresponse_headers\t" << tx.processResponseHeaders(200,"HTTP/1.1") << '\n';
        snapshot(label, "p3", tx);
        std::cout << "RET\t" << label << "\tresponse_body\t" << tx.processResponseBody() << '\n';
        std::cout << "RET\t" << label << "\tlogging\t" << tx.processLogging() << '\n';
        snapshot(label, "p5", tx);
    }
}
