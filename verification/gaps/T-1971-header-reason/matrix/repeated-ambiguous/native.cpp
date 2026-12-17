#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <cstdlib>

std::string hex(const std::string &s) {
    std::ostringstream out;
    for (unsigned char c : s) {
        out << std::hex << std::setw(2) << std::setfill('0') << (unsigned)c;
    }
    return out.str();
}

void snap(modsecurity::Transaction &transaction, const std::string &label, int stage) {
    std::cout << "snapshot case=" << label << " stage=" << stage
              << " count=" << transaction.m_rulesMessages.size() << "\n";
    size_t index = 0;
    for (const auto &message : transaction.m_rulesMessages) {
        std::cout << "record index=" << index++ << " id=" << message.m_rule.m_ruleId
                  << " phase=" << message.getPhase()
                  << " text_hex=" << hex(message.m_message)
                  << " data_hex=" << hex(message.m_data)
                  << " match_hex=" << hex(message.m_match)
                  << " reference_hex=" << hex(message.m_reference) << "\n";
    }
    modsecurity::ModSecurityIntervention intervention{};
    bool hit = transaction.intervention(&intervention);
    std::cout << "intervention=" << hit << " status=" << intervention.status
              << " disruptive=" << intervention.disruptive << "\n";
    if (intervention.url) free(intervention.url);
    if (intervention.log) free(intervention.log);
}

int main(int argc, char **argv) {
    modsecurity::ModSecurity engine;
    std::cout << "version=" << engine.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << loaded << " error=" << rules.getParserError() << "\n";
    if (loaded < 0) return 2;
    std::ifstream input(argv[2]);
    std::string line;
    while (std::getline(input, line)) {
        std::istringstream fields(line);
        std::string label, field;
        std::getline(fields, label, '\t');
        modsecurity::Transaction transaction(&engine, &rules, nullptr);
        std::cout << "case=" << label << " input_hex=" << hex(line) << "\n";
        snap(transaction, label, 0);
        std::cout << "connection="
                  << transaction.processConnection("127.0.0.1", 1997, "127.0.0.1", 80)
                  << "\n";
        std::cout << "uri=" << transaction.processURI("/palette", "PATCH", "1.1") << "\n";
        while (std::getline(fields, field, '\t')) {
            auto separator = field.find('=');
            std::cout << "add_header="
                      << transaction.addRequestHeader(field.substr(0, separator),
                                                      field.substr(separator + 1))
                      << "\n";
        }
        std::cout << "p1=" << transaction.processRequestHeaders() << "\n";
        snap(transaction, label, 1);
        std::cout << "p2=" << transaction.processRequestBody() << "\n";
        snap(transaction, label, 2);
        std::cout << "add_response="
                  << transaction.addResponseHeader("Content-Type", "text/plain") << "\n";
        std::cout << "p3=" << transaction.processResponseHeaders(200, "HTTP/1.1") << "\n";
        snap(transaction, label, 3);
        std::cout << "p4=" << transaction.processResponseBody() << "\n";
        snap(transaction, label, 4);
        std::cout << "p5=" << transaction.processLogging() << "\n";
        snap(transaction, label, 5);
    }
}
