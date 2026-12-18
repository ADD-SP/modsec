#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstdlib>
#include <iostream>
#include <string>
int main() {
    std::cout << modsecurity::ModSecurity().whoAmI() << '\n';
    for (const auto op : {"@rx", "@rxGlobal"}) {
        modsecurity::ModSecurity engine;
        modsecurity::RulesSet rules;
        const std::string source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"" + std::string(op)
            + " ^(pear|plum)$\" \"id:24,phase:1,deny,status:409,nolog,capture\"\n";
        const auto loaded = rules.load(source.c_str());
        for (const auto method : {"pear", "fig", "", "plum", "pear"}) {
            std::cout << "operator=" << op << " method=[" << method << "] load=" << (loaded >= 0);
            if (loaded < 0) { std::cout << " error=" << rules.getParserError() << '\n'; continue; }
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            const auto parsed = tx.processURI("/example", method, "1.1");
            const auto headers = tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention intervention{};
            intervention.status = 200;
            const auto interrupted = tx.intervention(&intervention);
            auto full = tx.m_collections.m_tx_collection->resolveFirst("0");
            auto group = tx.m_collections.m_tx_collection->resolveFirst("1");
            std::cout << " uri_ok=" << (parsed == 1) << " headers_ok=" << (headers == 1)
                << " intervention=" << interrupted << " status=" << intervention.status
                << " capture0=" << (full ? *full : "<absent>")
                << " capture1=" << (group ? *group : "<absent>") << '\n';
            std::free(intervention.url);
            std::free(intervention.log);
        }
    }
}
