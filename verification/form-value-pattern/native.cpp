// Offline labelled fruit transactions through the unmodified public API.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <cstring>
static void discard(void *, const void *) {}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    if (engine.whoAmI().find("3.0.17") == std::string::npos) return 7;
    engine.setServerLogCb(discard);
    modsecurity::RulesSet rules;
    if (rules.loadFromUri(argv[1]) < 0) return 3;
    const char *bodies[] = {"plum=pear&plum=peach&prune=plum", "plum=peach", "plum=pear&prune=plum&plum=peach", "prune=plum", ""};
    for (int i=0; i<5; ++i) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/garden", i==4 ? "GET" : "POST", "1.1");
        tx.addRequestHeader("Content-Type", "application/x-www-form-urlencoded");
        if (tx.processRequestHeaders()!=1) return 4;
        tx.appendRequestBody((const unsigned char*)bodies[i], std::strlen(bodies[i]));
        if (tx.processRequestBody()!=1) return 5;
        modsecurity::ModSecurityIntervention intervention{};
        if (tx.intervention(&intervention)) return 6;
        std::cout << "transaction=" << i << " stages=continue\n";
        for (const char *key : {"trace", "names", "copy", "1"}) {
            auto value=tx.m_collections.m_tx_collection->resolveFirst(key);
            std::cout << key << '=' << (value ? *value : "<absent>") << '\n';
        }
        for (const auto &m : tx.m_rulesMessages)
            std::cout << "message=" << m.m_rule.m_ruleId << '|' << m.m_message << '|' << m.m_data << '\n';
    }
}
