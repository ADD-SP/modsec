#include <modsecurity/modsecurity.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <sstream>
std::string hex(const std::string &s) {
    const char *digits = "0123456789abcdef";
    std::string out;
    for (unsigned char c : s) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::ifstream config(argv[1]);
    std::string source((std::istreambuf_iterator<char>(config)), {});
    if (rules.load(source.c_str()) < 0) return 3;
    std::ifstream cases(argv[2]);
    std::string line;
    while (std::getline(cases, line)) {
        auto first = line.find('\t'), second = line.find('\t', first + 1);
        auto label = line.substr(0, first);
        auto body = line.substr(first + 1, second - first - 1);
        std::istringstream headers(line.substr(second + 1));
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        if (tx.processURI("/garden", "POST", "1.1") != 1) return 4;
        std::string header;
        while (std::getline(headers, header, '|')) {
            auto colon = header.find(':');
            tx.addRequestHeader(header.substr(0, colon), header.substr(colon + 1));
        }
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
        if (tx.processRequestHeaders() != 1 || tx.processRequestBody() != 1 ||
            tx.processLogging() != 1) return 5;
        for (const auto &message : tx.m_rulesMessages)
            std::cout << label << " " << message.m_rule.m_ruleId << " " << hex(message.m_data) << "\n";
    }
}
