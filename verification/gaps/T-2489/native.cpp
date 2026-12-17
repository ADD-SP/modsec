// Ordinary fruit-label byte observations through the released transformation API.
#include <fstream>
#include <iomanip>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include "src/actions/transformations/transformation.h"
#include <modsecurity/modsecurity.h>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream cases(argv[1]);
    if (!cases) return 2;
    std::unique_ptr<modsecurity::actions::transformations::Transformation> transform(
        modsecurity::actions::transformations::Transformation::instantiate("t:htmlEntityDecode"));
    if (!transform) return 2;
    std::cout << "version=" << modsecurity::ModSecurity().whoAmI() << '\n';
    std::string line;
    unsigned count = 0, mismatches = 0, changes = 0;
    while (std::getline(cases, line)) {
        if (line.empty() || line[0] == '#') continue;
        auto first = line.find('\t');
        auto second = line.find('\t', first + 1);
        if (first == std::string::npos || second == std::string::npos) return 2;
        auto id = line.substr(0, first);
        auto input = line.substr(first + 1, second - first - 1);
        auto expected = line.substr(second + 1);
        std::string output = input;
        bool changed = transform->transform(output, nullptr);
        ++count;
        changes += changed;
        mismatches += output != expected;
        std::cout << id << '\t' << "changed=" << changed << '\t'
                  << "width=" << output.size() << '\t' << "hex=";
        for (unsigned char c : output)
            std::cout << std::hex << std::setw(2) << std::setfill('0') << unsigned(c);
        std::cout << std::dec << '\n';
    }
    std::cout << "cases=" << count << " changed=" << changes << " mismatches=" << mismatches << '\n';
    return mismatches ? 1 : 0;
}
