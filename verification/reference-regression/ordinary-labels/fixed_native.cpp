#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <sstream>
#include <filesystem>
#include <iostream>
std::string hex(const std::string &s) {
    const char *digits = "0123456789abcdef"; std::string out;
    for (unsigned char c : s) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
int main(int argc, char **) {
    if (argc != 1) return 10;
    std::ifstream f(std::filesystem::path(__FILE__).parent_path() / "fixtures.rules", std::ios::binary);
    std::ostringstream bytes; bytes << f.rdbuf(); if (!f || bytes.str().empty()) return 11;
    const std::string expected = R"FRUIT(SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:6501,phase:1,pass,log,msg:'fruit method',logdata:'method-data',tag:'fruit:synthetic',tag:'fruit:ordered'"
)FRUIT";
    if (bytes.str() != expected) return 14;
    std::cout << "READ\t" << hex(bytes.str()) << '\n';
    modsecurity::ModSecurity engine;
    std::cout << "VERSION\t" << engine.whoAmI() << '\n';
    engine.setConnectorInformation("ordinary-fixed-fruit/1");
    modsecurity::RulesSet rules; if (rules.load(bytes.str().c_str()) < 0) return 12;
    std::cout << "LOAD\taccepted\n";
    unsigned i = 0;
    for (const auto &[method, fruit] : { std::pair{"GET", "pear"}, {"POST", "pear"}, {"GET", "pear"}, {"GET", "apple"} }) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        const int c = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        const int u = tx.processURI("/fruit/item", method, "1.1");
        const int h = tx.addRequestHeader("X-Fruit", fruit);
        const int p = tx.processRequestHeaders();
        std::cout << "TX\t" << i << '\t' << method << '\t' << fruit << '\t' << c << ',' << u << ',' << h << ',' << p << '\t' << tx.m_rulesMessages.size() << '\n';
        if (c < 0 || u < 0 || h < 0 || p < 0) return 13;
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << "MSG\t" << i << '\t' << m.m_rule.m_ruleId << '\t' << hex(m.m_message) << '\t' << hex(m.m_data) << '\t';
            bool first = true;
            for (const auto &tag : m.m_tags) { if (!first) std::cout << ','; std::cout << hex(tag); first = false; }
            std::cout << '\n';
        }
        ++i;
    }
}
