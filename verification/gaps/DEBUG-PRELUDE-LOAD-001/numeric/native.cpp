// Inert public-API loading only: no destinations, transactions, or callbacks.
#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/debug_log.h>
int main() {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    for (const std::string value : {"1", "03", "12", "13", "17", "42", "99", "256", "300", "00013", "00256", "+3", "-1", "apple", "3.0", "\"3\"", ""}) {
        modsecurity::RulesSet rules;
        const std::string input = "SecDebugLogLevel " + value + "\n";
        const int result = rules.load(input.c_str());
        std::cout << '[' << value << "] " << (result >= 0 ? "accepted " : "rejected ");
        std::cout << rules.m_debugLog->getDebugLogLevel() << '\n';
    }
}
