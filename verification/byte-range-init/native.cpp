// Offline, ordinary byte-range probe; unmodified installed v3.0.17 only.
#include <iostream>
#include <memory>
#include <string>
#include "src/operators/operator.h"
#include "modsecurity/rule_with_actions.h"
#include "modsecurity/intervention.h"
#include "test/common/modsecurity_test_context.h"

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    const std::string parameter = argv[1], input = argv[2];
    if (parameter.find_first_not_of("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ,-+") != std::string::npos) return 2;
    modsecurity_test::ModSecurityTestContext context("byte-range-init");
    auto transaction = context.create_transaction();
    std::unique_ptr<modsecurity::operators::Operator> op(
        modsecurity::operators::Operator::instantiate("validateByteRange", parameter));
    if (!op) return 3;
    std::string error;
    const bool initialized = op->init("", &error);
    if (!initialized) std::cerr << "component: " << error << "\n";
    modsecurity::RuleWithActions rule{nullptr, nullptr, "probe.conf", 1};
    modsecurity::RuleMessage message{rule, transaction};
    // Official UNIT ignores init failure. Native constructor zeroes its table.
    const bool matched = op->evaluate(&transaction, &rule, input, message);
    const std::string text = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@validateByteRange " + parameter + "\" \"id:298201,phase:1,deny,status:409\"\n";
    const int loaded = context.m_modsec_rules.load(text.c_str());
    if (loaded < 0) std::cerr << "load: " << context.m_modsec_rules.getParserError() << "\n";
    std::cout << std::boolalpha << "{\"initialized\":" << initialized
              << ",\"component_match\":" << matched << ",\"accepted\":" << (loaded >= 0)
              << ",\"intervened\":";
    if (loaded >= 0) {
        auto tx = context.create_transaction();
        tx.processURI("/", input.c_str(), "1.1");
        tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention intervention{};
        const bool intervened = tx.intervention(&intervention);
        std::cout << intervened;
        modsecurity::intervention::free(&intervention);
    } else {
        std::cout << "null";
    }
    std::cout << "}\n";
}
