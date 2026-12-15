#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <fstream>
#include <iostream>
using namespace modsecurity;
int main(int argc, char **) {
    ModSecurity ms;
    ms.setConnectorInformation("capture-probe/1");
    const bool explicit_child = argc > 1;
    std::string rules =
        "SecRuleEngine On\n"
        "SecRule REQUEST_HEADERS:X-Starter \"@rx ^(apple)$\" \"id:9901,phase:1,pass,capture,chain\"\n"
        "SecRule TX:1 \"@streq apple\" \"chain\"\n"
        "SecRule REQUEST_HEADERS:X-Child \"@rx ^(plum)$\" \"setvar:TX.child=%{TX.1}" +
        std::string(explicit_child ? ",capture\"\n" : "\"\n") +
        "SecRule TX:child \"@streq plum\" \"id:9902,phase:1,deny,status:451\"\n"
        "SecRule TX:1 \"@streq apple\" \"id:9903,phase:1,deny,status:452\"\n";
    std::ofstream file("/tmp/capture-probe.conf");
    file << rules;
    file.close();
    RulesSet rs;
    std::cout << "load=" << rs.loadFromUri("/tmp/capture-probe.conf") << '\n';
    for (const auto &pair : {std::pair{"apple", "plum"}, {"plum", "plum"},
                             {"apple", "apple"}, {"apple", "pear"}}) {
        Transaction tx(&ms, &rs, nullptr);
        tx.processURI("/", "GET", "1.1");
        tx.addRequestHeader("X-Starter", pair.first);
        tx.addRequestHeader("X-Child", pair.second);
        int rc = tx.processRequestHeaders();
        ModSecurityIntervention intervention{};
        bool has = tx.intervention(&intervention);
        std::cout << pair.first << '/' << pair.second << " rc=" << rc
                  << " intervention=" << has << " status=" << intervention.status << '\n';
    }
}
