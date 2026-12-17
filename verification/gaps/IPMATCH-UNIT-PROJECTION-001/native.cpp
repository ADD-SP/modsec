// Pure, in-memory public C++ component calls; no transactions or rules.
#include <iostream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "src/utils/ip_tree.h"
int main() {
    modsecurity::ModSecurity version;
    std::cerr << version.whoAmI() << "\n";
    const std::string rows[][3] = {
        {"original-16", "10.0.0.0/100", "10.10.10.11"},
        {"documentation-invalid", "192.0.2.0/100", "192.0.2.1"},
        {"documentation-match", "192.0.2.0/24", "192.0.2.1"},
        {"documentation-outside", "192.0.2.0/24", "198.51.100.1"},
        {"documentation-exact", "192.0.2.1/32", "192.0.2.1"},
        {"documentation-empty", "", "192.0.2.1"},
        {"documentation-partial", "192.0.2.0/24,198.51.100.0/100", "192.0.2.1"}
    };
    for (const auto &row : rows) {
        modsecurity::Utils::IpTree tree;
        std::string error;
        const bool initialized = tree.addFromBuffer(row[1], &error);
        std::cout << row[0] << '\t' << row[1] << '\t' << row[2]
                  << "\tinitialized\t" << initialized << "\tobserved\t"
                  << tree.contains(row[2]) << "\terror\t" << error << '\n';
    }
}
