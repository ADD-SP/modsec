#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <fstream>
#include <iostream>
#include <string>

int main() {
    modsecurity::ModSecurity engine;
    for (const std::string value : {"0", "1", "2", "3", "4", "255", "256",
                                    "999999999999", "00", "0002", "01",
                                    "18446744073709551615",
                                    "18446744073709551616", "-1", "", "fruit"}) {
        const std::string path = "/tmp/t942-cookie-format.conf";
        std::ofstream file(path);
        file << "SecCookieFormat";
        if (!value.empty()) file << " " << value;
        file << "\nSecRuleEngine On\n";
        file.close();
        modsecurity::RulesSet rules;
        std::cout << "value=" << (value.empty() ? "<missing>" : value)
                  << " load=" << rules.loadFromUri(path.c_str()) << "\n";
    }
}
