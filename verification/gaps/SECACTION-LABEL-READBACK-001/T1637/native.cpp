#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <sstream>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "version=" << engine.whoAmI() << "\n";
#ifdef LOAD_FILE
    int loaded = rules.loadFromUri(argv[1]);
#else
    std::ifstream conf(argv[1]);
    if (!conf) return 3;
    std::string raw((std::istreambuf_iterator<char>(conf)), {});
    int loaded = rules.load(raw.c_str());
#endif
    std::cout << "load_raw=" << loaded << "\n";
    if (loaded < 0) { std::cout << "error=" << rules.getParserError() << "\n"; return 0; }
    std::ifstream inputs(argv[2]);
    if (!inputs) return 4;
    std::string line;
    int index = 0;
    while (std::getline(inputs,line)) {
        std::istringstream row(line);
        std::string method, uri, version;
        if (!std::getline(row,method,'\t') || !std::getline(row,uri,'\t') ||
            !std::getline(row,version)) return 5;
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        int connection = tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
        int uri_result = tx.processURI(uri.c_str(),method.c_str(),version.c_str());
        int phase = tx.processRequestHeaders();
        std::cout << "tx=" << ++index << " method=" << method << " uri=" << uri
                  << " connection_raw=" << connection << " uri_raw=" << uri_result
                  << " phase1_raw=" << phase << "\n";
        for (const auto &message : tx.m_rulesMessages)
            std::cout << message.m_rule.m_ruleId << "|" << message.m_message << "|" << message.m_data << "\n";
        std::cout << "events=" << tx.m_rulesMessages.size() << "\n";
    }
}
