#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
#include <stdexcept>
std::string hex(const std::string &s) {
    std::ostringstream out;
    for (unsigned char c : s) out << std::hex << std::setw(2) << std::setfill('0') << unsigned(c);
    return out.str();
}
std::string unhex(const std::string &s) {
    if (s == "-") return {};
    std::string out;
    for (size_t i = 0; i < s.size(); i += 2) out += char(std::stoul(s.substr(i, 2), nullptr, 16));
    return out;
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "runtime=" << engine.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int load = rules.loadFromUri(argv[1]);
    std::cout << "load=" << load << " errors=" << rules.getParserError() << "\n";
    if (load < 0) return 3;
    std::ifstream inputs(argv[2]);
    if (!inputs) return 4;
    std::string line;
    while (std::getline(inputs, line)) {
        std::istringstream row(line);
        std::string label, method, encoded, missing;
        row >> label >> method >> encoded >> missing;
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        int uri = tx.processURI("/fruit", method.c_str(), "1.1");
        int fruit = -1, absent = -1;
        if (encoded != "-") fruit = tx.addRequestHeader("X-Fruit", unhex(encoded));
        if (missing == "empty") absent = tx.addRequestHeader("X-Missing", "");
        int phase = tx.processRequestHeaders();
        std::cout << "case=" << label << " method=" << method << " fruit_hex=" << encoded
                  << " X-Missing=" << missing << " uri_rc=" << uri << " fruit_rc=" << fruit
                  << " missing_rc=" << absent << " phase_rc=" << phase
                  << " messages=" << tx.m_rulesMessages.size() << "\n";
        size_t occurrence = 0;
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << " occurrence=" << occurrence++ << " id=" << m.m_rule.m_ruleId
                      << " msg_hex=" << hex(m.m_message) << " data_hex=" << hex(m.m_data)
                      << " tags_count=" << m.m_tags.size();
            size_t index = 0;
            for (const auto &tag : m.m_tags) std::cout << " tag[" << index++ << "]=" << hex(tag);
            std::cout << "\n";
        }
    }
}
