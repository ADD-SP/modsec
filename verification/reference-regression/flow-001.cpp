#include <modsecurity/rules_set.h>
#include <iostream>
int main() {
    modsecurity::RulesSet rules;
    std::cout << rules.loadFromUri("verification/reference-regression/flow-001.rules") << '\n';
}
