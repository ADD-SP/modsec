// Load-only public API probe; synthetic labels, default audit engine Off.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <iomanip>
#include <string>
int main() {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << "\n";
    const char* cases[] = {
        "SecAuditLogStorageDir garden\n",
        "secauditlogstoragedir garden\n",
        "SecAuditLogStorageDir \"garden path\"\n",
        "SecAuditLogStorageDir garden path\n",
        "SecAuditLogStorageDir ./Garden_01-(pear):*\\branch\n",
        "SecAuditLogStorageDir \"\"\n",
        "SecAuditLogStorageDir\n",
        "SecAuditLogStorageDir garden?\n",
        "SecAuditLogStorageDir garden+pear\n",
        "SecAuditLogStorageDir 'garden'\n",
        "SecAuditLogStorageDir \"garden\n",
        "SecAuditLogStorageDir garden\"\n",
        "SecAuditLogStorageDir \"garden\" pear\n",
        "SecAuditLogStorageDir garden\tpear\n",
        "SecAuditLogStorageDir garden # pear\n",
        "SecAuditLogStorageDir \" \"\n",
        "SecAuditLogStorageDir garden\nSecAuditLogStorageDir pear\n",
    };
    for (const auto* input : cases) {
        modsecurity::RulesSet rules;
        int result = rules.load(input, "synthetic-garden");
        std::cout << std::quoted(input) << " => " << result << "\n";
    }
}
