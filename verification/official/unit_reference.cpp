// Direct unit executor for the unmodified ModSecurity 3.0.17 published API.
// Input rows are TSV: mode, name, param-hex, input-hex, capture, override.
// Output rows are TSV: ret, output-hex, error-hex. Hex preserves arbitrary bytes.
#include <iostream>
#include <signal.h>
#include <unistd.h>
#include <memory>
#include <sstream>
#include <string>
#include <vector>

#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/rule_with_actions.h"
#include "modsecurity/actions/action.h"
#include "src/operators/operator.h"
#include "src/actions/capture.h"
#include "src/actions/transformations/transformation.h"
#include "src/operators/libinjection_adapter.h"

using modsecurity::actions::transformations::Transformation;
using modsecurity::operators::Operator;

namespace {
injection_result_t forced_sqli_error(const char *, size_t, char *) {
    return LIBINJECTION_RESULT_ERROR;
}
injection_result_t forced_xss_error(const char *, size_t) {
    return LIBINJECTION_RESULT_ERROR;
}
}

static std::string unhex(const std::string &s) {
    if (s == "-") return {};
    std::string out;
    for (size_t i = 0; i + 1 < s.size(); i += 2) {
        unsigned int value = 0;
        std::istringstream in(s.substr(i, 2));
        in >> std::hex >> value;
        out.push_back(static_cast<char>(value));
    }
    return out;
}
static std::string hex(const std::string &s) {
    static const char digits[] = "0123456789abcdef";
    std::string out;
    for (unsigned char c : s) { out.push_back(digits[c >> 4]); out.push_back(digits[c & 15]); }
    return out;
}
int main() {
    modsecurity::ModSecurity ms;
    modsecurity::RulesSet rules;
    std::string row;
    while (std::getline(std::cin, row)) {
        // Bound each invocation independently. If a third-party operator hangs,
        // the process dies and the Rust supervisor records this exact row as a
        // child-death transport failure before restarting the executor.
        alarm(30);
        std::vector<std::string> f;
        size_t start = 0;
        for (size_t i = 0; i <= row.size(); ++i) {
            if (i == row.size() || row[i] == '\t') {
                f.push_back(row.substr(start, i - start)); start = i + 1;
            }
        }
        if (f.size() < 5) { alarm(0); std::cout << "error\t\t" << hex("expected mode, name, param, input and capture fields") << '\n'; continue; }
        while (f.size() < 6) f.emplace_back();
        try {
            const std::string mode=f[0], name=f[1], param=unhex(f[2]), input=unhex(f[3]);
            const bool capture=f[4]=="1";
            modsecurity::operators::clearLibinjectionOverridesForTesting();
            if (f[5] == "error") {
                if (name == "detectSQLi") modsecurity::operators::setLibinjectionSQLiOverrideForTesting(forced_sqli_error);
                if (name == "detectXSS") modsecurity::operators::setLibinjectionXSSOverrideForTesting(forced_xss_error);
            }
            modsecurity::Transaction tx(&ms, &rules, nullptr);
            std::string output;
            int ret=0;
            if (mode == "operator") {
                std::unique_ptr<Operator> op(Operator::instantiate(name, param));
                if (!op) throw std::runtime_error("operator instantiation returned null");
                std::string error;
                if (!op->init("unit", &error)) throw std::runtime_error(error);
                modsecurity::Actions *actions = nullptr;
                if (capture) { actions = new modsecurity::Actions(); actions->push_back(new modsecurity::actions::Capture("capture")); }
                modsecurity::RuleWithActions rule(actions, nullptr, "dummy.conf", -1);
                modsecurity::RuleMessage message(rule, tx);
                ret=op->evaluate(&tx, &rule, input, message) ? 1 : 0;
                if (capture) { auto value=tx.m_collections.m_tx_collection->resolveFirst("0"); if (value) output=*value; }
            } else if (mode == "transformation") {
                std::unique_ptr<Transformation> t(Transformation::instantiate("t:" + name));
                if (!t) throw std::runtime_error("transformation instantiation returned null");
                output=input; ret=t->transform(output, &tx) ? 1 : 0;
            } else throw std::runtime_error("unsupported unit mode");
            alarm(0);
            std::cout << ret << '\t' << (output.empty() ? "-" : hex(output)) << "\t-\n";
        } catch (const std::exception &e) {
            alarm(0);
            std::cout << "error\t\t" << hex(e.what()) << '\n';
        }
    }
}
