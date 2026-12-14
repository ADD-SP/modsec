// Test-only caller of ModSecurity's operator and transformation APIs.
// Input: TSV kind, name, argument, value. Expected values are never input.
#include <iostream>
#include <memory>
#include <string>
#include "src/operators/operator.h"
#include "src/actions/transformations/transformation.h"

int main() {
    std::string line;
    while (std::getline(std::cin, line)) {
        const auto a = line.find('\t');
        const auto b = a == std::string::npos ? a : line.find('\t', a + 1);
        const auto c = b == std::string::npos ? b : line.find('\t', b + 1);
        if (a == std::string::npos || b == std::string::npos || c == std::string::npos) {
            std::cerr << "invalid input row\n"; return 2;
        }
        const auto kind = line.substr(0, a), name = line.substr(a + 1, b - a - 1);
        const auto arg = line.substr(b + 1, c - b - 1);
        std::string value = line.substr(c + 1);
        if (kind == "tfn") {
            std::unique_ptr<modsecurity::actions::transformations::Transformation> t(
                modsecurity::actions::transformations::Transformation::instantiate("t:" + name));
            if (!t) { std::cout << "ERROR\tunknown transformation\n"; continue; }
            // Match upstream unit.cc: transform's return value is not the
            // test result; the transformed value is the observable output.
            t->transform(value, nullptr);
            std::cout << "OK\t" << value << '\n';
        } else if (kind == "op") {
            std::unique_ptr<modsecurity::operators::Operator> op(
                modsecurity::operators::Operator::instantiate(name, arg));
            if (!op) { std::cout << "ERROR\tunknown operator\n"; continue; }
            std::string error;
            op->init("", &error);
            const bool matched = op->evaluate(nullptr, value);
            std::cout << (matched ? "MATCH" : "NO_MATCH") << '\t' << value << '\n';
        } else { std::cerr << "invalid kind\n"; return 2; }
    }
}
