#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>

#include <iostream>
#include <string>

int main(int argc, char **argv) {
    if (argc != 2) {
        std::cerr << "usage: native_client FIXTURE_DIRECTORY\n";
        return 2;
    }
    for (int index = 1; index <= 5; ++index) {
        const std::string path = std::string(argv[1]) + "/" + std::to_string(index) + ".conf";
        modsecurity::RulesSet rules;
        const int errors = rules.loadFromUri(path.c_str());
        const std::string value = rules.m_secWebAppId.m_value;
        std::cout << index << " errors=" << errors << " set=" << rules.m_secWebAppId.m_set
                  << " bytes=" << value.size() << " value=";
        for (unsigned char byte : value) {
            if (byte == '"') std::cout << "<DQ>";
            else std::cout << byte;
        }
        std::cout << '\n';
        if (errors != 0) return 1;
    }
}
