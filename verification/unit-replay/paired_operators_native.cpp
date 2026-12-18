// Test-only caller of ModSecurity's operator and transformation APIs.
// Input: seven tab-separated hex fields: request ID, kind, name, parameter,
// value, capture flag, and the exact input bytes for correlation.
#include <iostream>
#include <memory>
#include <string>
#include <set>
#include <vector>
#include <stdexcept>

static std::string unhex(const std::string& s) {
    if (s.size() % 2) throw std::runtime_error("odd hex field");
    std::string out;
    for (size_t i = 0; i < s.size(); i += 2) {
        auto digit = [](char c) -> unsigned int {
            if (c >= '0' && c <= '9') return c - '0';
            if (c >= 'a' && c <= 'f') return c - 'a' + 10;
            throw std::runtime_error("invalid hex field");
        };
        out.push_back(static_cast<char>((digit(s[i]) << 4) | digit(s[i + 1])));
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
#include "modsecurity/actions/action.h"
#include "src/actions/capture.h"
#include "modsecurity/rule_with_actions.h"
#include "test/common/modsecurity_test_context.h"

int main() {
    std::string line;
    while (std::getline(std::cin, line)) {
        if (line.size() > 1024 * 1024) { std::cerr << "input row too large\n"; return 2; }
        std::vector<std::string> fields;
        size_t from = 0;
        for (;;) {
            const auto separator = line.find('\t', from);
            fields.push_back(line.substr(from, separator == std::string::npos ? separator : separator - from));
            if (separator == std::string::npos) break;
            from = separator + 1;
        }
        if (fields.size() != 7) { std::cerr << "invalid input row\n"; return 2; }
        auto field = [&](size_t index) { return unhex(fields[index]); };
        std::string id, kind, name, arg, value, capture, input;
        try { id=field(0); kind=field(1); name=field(2); arg=field(3);
              value=field(4); capture=field(5); input=field(6); }
        catch (const std::exception&) { std::cerr << "invalid hex input row\n"; return 2; }
        if (id.empty() || input != value || (capture != "0" && capture != "1")) { std::cerr << "invalid correlation fields\n"; return 2; }
        const auto prefix = id + "\t" + hex(input) + "\t";
        // Match the upstream unit harness: each individual case gets its own
        // context and a real transaction, never a null transaction pointer.
        modsecurity_test::ModSecurityTestContext context("ModSecurity-unit reference runner");
        auto transaction = context.create_transaction();
        const std::set<std::string> supported = {
            "beginsWith", "contains", "containsWord", "endsWith", "streq", "strmatch", "within",
            "eq", "ge", "gt", "le", "lt", "ipMatch", "pm", "noMatch", "unconditionalMatch",
            "geoLookup", "rx", "rxGlobal", "detectSQLi", "detectXSS", "verifyCC", "verifyssn", "verifycpf", "verifysvnr", "pmFromFile", "validateByteRange", "validateUrlEncoding", "validateUtf8Encoding"
        };
        if (kind == "op" && supported.count(name)) {
            if (name == "pmFromFile" && (arg.empty() || arg[0] == '/' ||
                arg.find("..") != std::string::npos || arg.find(':') != std::string::npos ||
                arg.find_first_of(" \t\r\n") != std::string::npos)) {
                std::cerr << "invalid local resource path\n"; return 2;
            }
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
                std::cout << prefix << "ERROR\tunknown operator\n";
                continue;
            }
            if (!op) { std::cout << prefix << "ERROR\tunknown operator\n"; continue; }
            std::string error;
            const bool initialized = op->init(name == "pmFromFile" ? "/opt/modsecurity-3.0.17/test/unit-reference.conf" : "", &error);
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
            std::cout << prefix << (initialized ? "1" : "0") << '\t' << (matched ? "MATCH" : "NO_MATCH") << '\t' << hex(captured) << '\t' << hex(error) << '\n';
        } else { std::cerr << "invalid kind\n"; return 2; }
    }
}
