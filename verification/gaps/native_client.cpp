#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    for (int i = 1; i <= 5; ++i) {
        std::string path = std::string(argv[1]) + "/" + std::to_string(i) + ".conf";
        modsecurity::RulesSet rules;
        int errors = rules.loadFromUri(path.c_str());
        std::cout << i << " errors=" << errors << " set=" << rules.m_secWebAppId.m_set
                  << " bytes=" << rules.m_secWebAppId.m_value.size() << " value=";
        for (unsigned char c : rules.m_secWebAppId.m_value) {
            if (c == '"') std::cout << "<DQ>";
            else std::cout << c;
        }
        std::cout << '\n';
    }
}
