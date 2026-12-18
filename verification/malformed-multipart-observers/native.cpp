// Offline public-API probes; no instrumentation or production linkage.
#include <cstdlib>
#include <iostream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/rule_message.h"

int main() {
    std::cout << modsecurity::ModSecurity().whoAmI() << '\n';
    for (int scenario = 0; scenario < 3; ++scenario) {
        const std::string rules_text = std::string("SecRuleEngine On\n") +
            (scenario == 0 ?
             "SecRule REQUEST_METHOD \"@streq POST\" \"id:630,phase:1,pass,msg:'prefix'\"\n"
             "SecRule REQUEST_METHOD \"@streq POST\" \"id:632,phase:1,pass,msg:'also retained'\"\n"
             "SecRule MULTIPART_STRICT_ERROR \"@streq 0\" \"id:631,phase:2,pass,msg:'failed'\"\n" :
             scenario == 1 ?
             "SecRule REQUEST_METHOD \"@streq GET\" \"id:643,phase:1,pass,nolog,chain\"\n"
             "SecRule ARGS:fruit \"@streq apple\" \"id:647,setvar:TX.picked=plum\"\n"
             "SecRule MULTIPART_STRICT_ERROR \"@streq 0\" \"id:644,phase:2,pass,nolog\"\n" :
             "SecRule MULTIPART_STRICT_ERROR \"@streq 0\" \"id:910001,phase:2,deny,status:403\"\n");
        modsecurity::ModSecurity engine;
        modsecurity::RulesSet rules;
        const int loaded = rules.load(rules_text.c_str());
        std::cout << "scenario=" << scenario << " load=" << loaded
                  << " error=" << rules.getParserError() << '\n';
        if (loaded < 0) return 2;
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/?fruit=apple", scenario == 1 ? "GET" : "POST", "HTTP/1.1");
        tx.addRequestHeader("Content-Type", "multipart/form-data; boundary=b");
        const int headers = tx.processRequestHeaders();
        const std::string body = "not multipart";
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
        const int processed = tx.processRequestBody();
        modsecurity::ModSecurityIntervention intervention{};
        const bool intervened = tx.intervention(&intervention);
        const auto picked = tx.m_collections.m_tx_collection->resolveFirst("picked");
        std::cout << "headers=" << headers << " body=" << processed
                  << " intervention=" << intervened << " status=" << intervention.status
                  << " strict=" << *tx.m_variableMultipartStrictError.evaluate()
                  << " picked=" << (picked ? *picked : "<absent>")
                  << " messages=" << tx.m_rulesMessages.size() << '\n';
        for (const auto &message : tx.m_rulesMessages)
            std::cout << "message=" << message.m_rule.m_ruleId << '\n';
        free(intervention.url);
        free(intervention.log);
    }
}
