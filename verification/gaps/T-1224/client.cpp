#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <iterator>
#include <stdexcept>
#include <string>
#include <vector>

std::string read(const std::string &path) {
    std::ifstream f(path, std::ios::binary);
    if (!f) throw std::runtime_error("cannot read " + path);
    return {std::istreambuf_iterator<char>(f), std::istreambuf_iterator<char>()};
}
std::string hex(const std::string &s) {
    static const char digits[] = "0123456789abcdef";
    std::string out;
    for (unsigned char c : s) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
int main(int argc, char **argv) {
    if (argc != 2) { std::cerr << "usage: client fixture-directory\n"; return 2; }
    try {
        const std::string root = argv[1];
        modsecurity::ModSecurity engine;
        modsecurity::RulesSet rules;
        std::cout << "runtime=" << engine.whoAmI() << "\n";
        int loaded = rules.loadFromUri((root + "/rules.conf").c_str());
        std::cout << "load=" << loaded << "\n";
        if (loaded < 0) { std::cerr << rules.getParserError() << "\n"; return 1; }
        std::ifstream cases(root + "/cases.tsv");
        if (!cases) throw std::runtime_error("missing cases.tsv");
        std::string line;
        while (std::getline(cases, line)) {
            auto a = line.find('\t'), b = line.find('\t', a + 1);
            if (a == std::string::npos || b == std::string::npos) throw std::runtime_error("bad case");
            std::string name = line.substr(0,a), selector = line.substr(a+1,b-a-1), input = line.substr(b+1);
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            int connection = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
            int uri = tx.processURI("/fruit", "GET", "1.1");
            int host = tx.addRequestHeader(std::string("Host"), std::string("fruit.invalid"));
            std::string fruit = read(root + "/" + selector);
            int fruit_header = tx.addRequestHeader(std::string("X-Fruit"), fruit);
            int header = -999;
            std::string value;
            if (input != "-") {
                value = read(root + "/" + input);
                header = tx.addRequestHeader(std::string("X-Label"), value);
            }
            int phase = tx.processRequestHeaders();
            std::cout << "case=" << name << " method=GET selector=" << selector << " selector_hex=" << hex(fruit) << " input=" << input
                      << " value_len=" << value.size() << " value_hex=" << hex(value)
                      << " connection=" << connection << " uri=" << uri << " host=" << host
                      << " fruit_header=" << fruit_header << " label_header=" << header << " phase1=" << phase
                      << " retained=" << tx.m_rulesMessages.size() << "\n";
            size_t occurrence = 0;
            for (const auto &message : tx.m_rulesMessages) {
                std::cout << "message[" << occurrence++ << "] rule=" << message.m_rule.m_ruleId
                          << " phase=" << message.getPhase()
                          << " msg_len=" << message.m_message.size() << " msg_hex=" << hex(message.m_message)
                          << " data_len=" << message.m_data.size() << " data_hex=" << hex(message.m_data)
                          << " tags=" << message.m_tags.size() << "\n";
                size_t tag = 0;
                for (const auto &s : message.m_tags)
                    std::cout << "tag[" << tag++ << "] len=" << s.size() << " hex=" << hex(s) << "\n";
            }
        }
    } catch (const std::exception &e) { std::cerr << e.what() << "\n"; return 1; }
}
