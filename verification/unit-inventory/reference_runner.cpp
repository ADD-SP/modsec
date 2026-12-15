// Test-only caller of ModSecurity's operator and transformation APIs.
// Input: five tab-separated hex fields: kind, name, parameter, value, capture flag.
#include <iostream>
#include <memory>
#include <string>
#include <sstream>
#include <stdexcept>

static std::string unhex(const std::string& s) {
    if (s.size() % 2) throw std::runtime_error("odd hex field");
    std::string out;
    for (size_t i = 0; i < s.size(); i += 2) {
        unsigned int byte = 0;
        std::istringstream in(s.substr(i, 2)); in >> std::hex >> byte;
        if (!in || byte > 255) throw std::runtime_error("invalid hex field");
        out.push_back(static_cast<char>(byte));
    }
    return out;
}
static std::string hex(const std::string& s) {
    static const char digits[] = "0123456789abcdef";
    std::string out; out.reserve(s.size() * 2);
    for (unsigned char c : s) { out.push_back(digits[c >> 4]); out.push_back(digits[c & 15]); }
    return out;
}
#include "src/operators/operator.h"
#include "src/actions/transformations/transformation.h"
#include "modsecurity/actions/action.h"
#include "src/actions/capture.h"
#include "modsecurity/rule_with_actions.h"
#include "test/common/modsecurity_test_context.h"

int main() {
    std::string line;
    while (std::getline(std::cin, line)) {
        const auto a = line.find('\t');
        const auto b = a == std::string::npos ? a : line.find('\t', a + 1);
        const auto c = b == std::string::npos ? b : line.find('\t', b + 1);
        const auto d = c == std::string::npos ? c : line.find('\t', c + 1);
        if (a == std::string::npos || b == std::string::npos || c == std::string::npos || d == std::string::npos) {
            std::cerr << "invalid input row\n"; return 2;
        }
        std::string kind, name, arg, value, capture;
        try { kind=unhex(line.substr(0,a)); name=unhex(line.substr(a+1,b-a-1));
              arg=unhex(line.substr(b+1,c-b-1)); value=unhex(line.substr(c+1,d-c-1)); capture=unhex(line.substr(d+1)); }
        catch (const std::exception&) { std::cerr << "invalid hex input row\n"; return 2; }
        // Match the upstream unit harness: each individual case gets its own
        // context and a real transaction, never a null transaction pointer.
        modsecurity_test::ModSecurityTestContext context("ModSecurity-unit reference runner");
        auto transaction = context.create_transaction();
        if (kind == "tfn") {
            std::unique_ptr<modsecurity::actions::transformations::Transformation> t(
                modsecurity::actions::transformations::Transformation::instantiate("t:" + name));
            if (!t) { std::cout << "ERROR\tunknown transformation\n"; continue; }
            // Match upstream unit.cc: transform's return value is not the
            // test result; the transformed value is the observable output.
            t->transform(value, &transaction);
            std::cout << "OK\t" << hex(value) << '\n';
        } else if (kind == "op") {
            std::unique_ptr<modsecurity::Actions> actions;
            if (capture == "1") {
                actions = std::make_unique<modsecurity::Actions>();
                actions->push_back(new modsecurity::actions::Capture("capture"));
            }
            std::unique_ptr<modsecurity::operators::Operator> op;
            try {
                op.reset(modsecurity::operators::Operator::instantiate(name, arg));
            } catch (const std::exception&) {
                // Unknown native operator names (including rule-language
                // spellings such as @rx) are input errors, not runner failures.
                std::cout << "ERROR\tunknown operator\n";
                continue;
            }
            if (!op) { std::cout << "ERROR\tunknown operator\n"; continue; }
            std::string error;
            op->init("", &error);
            modsecurity::RuleWithActions rule{actions.release(), nullptr, "dummy.conf", -1};
            modsecurity::RuleMessage message{rule, transaction};
            const bool matched = op->evaluate(&transaction, &rule, value, message);
            // unit.cc leaves UnitTestResult::output default-empty. Only the
            // TX:0 projection below is observable when capture was requested;
            // never substitute the operator input for absent capture data.
            std::string captured;
            if (capture == "1") {
                captured.clear();
                auto tx0 = transaction.m_collections.m_tx_collection->resolveFirst("0");
                if (tx0 != nullptr) captured = *tx0;
            }
            std::cout << (matched ? "MATCH" : "NO_MATCH") << '\t' << hex(captured) << '\n';
        } else { std::cerr << "invalid kind\n"; return 2; }
    }
}
