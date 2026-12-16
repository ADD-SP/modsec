#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <iomanip>
#include <sstream>
#include <string>
std::string hex(const std::string &s) {
    std::ostringstream out;
    for (unsigned char c : s) out << std::hex << std::setfill('0') << std::setw(2) << (unsigned)c;
    return out.str();
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    const std::string mode = argv[1], path = argv[2];
    if (mode != "file" && mode != "memory") return 2;
    std::ifstream in(path, std::ios::binary);
    if (!in) return 2;
    const std::string config((std::istreambuf_iterator<char>(in)), {});
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "version=" << engine.whoAmI() << "\nmode=" << mode << "\npath=" << path << "\nconfig_hex=" << hex(config) << '\n';
    int loaded = mode == "file" ? rules.loadFromUri(path.c_str()) : rules.load(config.c_str(), path);
    std::cout << "load=" << loaded << "\nerror_hex=" << hex(rules.getParserError()) << '\n';
    if (loaded < 0) return 0;
    int n = 0;
    for (const char *method : {"GET", "POST", "GET"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        int uri = tx.processURI("/fruit", method, "1.1");
        int headers = tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention it;
        modsecurity::intervention::clean(&it);
        bool intervention = tx.intervention(&it);
        std::cout << "tx=" << n++ << " method=" << method << " uri=" << uri << " headers=" << headers
                  << " intervention=" << intervention << " disruptive=" << it.disruptive << " status=" << it.status
                  << " messages=" << tx.m_rulesMessages.size() << '\n';
        size_t index = 0;
        for (const auto &msg : tx.m_rulesMessages) {
            std::cout << "message=" << index++ << " id=" << msg.m_rule.m_ruleId << " phase=" << msg.getPhase()
                      << " msg_hex=" << hex(msg.m_message) << " data_hex=" << hex(msg.m_data) << '\n';
        }
        modsecurity::intervention::free(&it);
    }
}
