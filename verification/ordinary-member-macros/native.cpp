// Offline ordinary synthetic rules, using unmodified public v3.0.17 APIs.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <iostream>
#include <iomanip>
static void discard_log(void *, const void *) {}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    engine.setServerLogCb(discard_log);
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "load=" << (loaded >= 0) << '\n';
    if (loaded < 0) { std::cout << rules.getParserError(); return 1; }
    for (const char *cookie : {"orchard=peach; orchard=plum", "orchard=plum; ORCHARD=peach", "orchard=peach; orchard=", "orchard=", "other=plum", ""}) {
    for (const char *uri : {"/garden?resource=peach", "/garden?resource=peach&resource=plum", "/garden?RESOURCE=plum&resource=peach", "/garden?resource=", "/garden", "/garden?resource=peach"}) {
        const char *method = "GET";
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI(uri, method, "1.1");
        tx.addRequestHeader("Cookie", cookie);
        std::cout << "cookie=" << cookie << '\n';
        std::cout << "uri=" << uri << '\n';
        std::cout << "method=" << method << " headers=" << tx.processRequestHeaders() << '\n';
        auto value = tx.m_collections.m_tx_collection->resolveFirst("copy");
        std::cout << "copy=" << (value ? *value : "<absent>") << '\n';
        for (const auto &record : tx.m_rulesMessages)
            std::cout << "record=" << record.m_rule.m_ruleId
                      << " msg=" << record.m_message << " data=" << record.m_data
                      << " severity=" << record.m_severity << '\n';
    }
    }
}
