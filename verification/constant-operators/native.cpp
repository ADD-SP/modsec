// Fresh synthetic inputs; public production component declarations only.
#include <iostream>
#include <string>
#include <vector>
#include "modsecurity/modsecurity.h"
#include "src/operators/unconditional_match.h"
#include "src/operators/no_match.h"

int main() {
    modsecurity::ModSecurity library;
    std::cerr << library.whoAmI() << '\n';
    modsecurity::operators::UnconditionalMatch yes;
    modsecurity::operators::NoMatch no;
    const std::vector<std::string> inputs{
        "marigold", "ceramic bowl", "", std::string(1, '\0'),
        std::string("iris\0petal", 10), std::string(1, static_cast<char>(0xff))};
    for (std::size_t index = 0; index < inputs.size(); ++index) {
        // These production components ignore the transaction pointer. No
        // transaction is constructed and neither rule loading nor execution runs.
        std::cout << index << '|' << yes.evaluate(nullptr, inputs[index])
                  << '|' << no.evaluate(nullptr, inputs[index]) << '\n';
    }
}
