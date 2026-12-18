#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstdlib>
#include <iostream>
#include <string>
int main() {
    std::cout << modsecurity::ModSecurity().whoAmI() << '\n';
    for (const auto op : {"@rx", "@rxGlobal"}) {
        for (const auto limit : {0u, 1000u, 10000000u, 10000001u, 4294967295u}) {
            for (const bool dynamic : {false, true}) {
                modsecurity::ModSecurity engine;
                modsecurity::RulesSet rules;
                const std::string operand = dynamic ? "%{TX.pattern}" : "^/(apple|pear|plum)$";
                const std::string source = "SecRuleEngine On\nSecPcreMatchLimit " + std::to_string(limit)
                    + "\nSecAction \"id:73110,phase:1,pass,nolog,setvar:TX.pattern=^/(apple|pear|plum)$\"\n"
                      "SecRule REQUEST_URI \"" + op + " " + operand + "\" \"id:73111,phase:1,deny,status:409,nolog,capture\"\n";
                const auto loaded = rules.load(source.c_str());
                for (const auto uri : {"/pear", "/fig", "/plum"}) {
                    std::cout << "operator=" << op << " limit=" << limit << " dynamic=" << dynamic
                        << " uri=" << uri << " load=" << loaded << " configured=" << rules.m_pcreMatchLimit.m_value;
                    if (loaded < 0) { std::cout << " error=" << rules.getParserError() << '\n'; continue; }
                    modsecurity::Transaction tx(&engine, &rules, nullptr);
                    const auto parsed = tx.processURI(uri, "GET", "1.1");
                    const auto headers = tx.processRequestHeaders();
                    modsecurity::ModSecurityIntervention intervention{};
                    intervention.status = 200;
                    const auto interrupted = tx.intervention(&intervention);
                    auto full = tx.m_collections.m_tx_collection->resolveFirst("0");
                    auto group = tx.m_collections.m_tx_collection->resolveFirst("1");
                    std::cout << " uri_result=" << parsed << " headers=" << headers
                        << " intervention=" << interrupted << " status=" << intervention.status
                        << " capture0=" << (full ? *full : "<absent>")
                        << " capture1=" << (group ? *group : "<absent>") << '\n';
                    std::free(intervention.url);
                    std::free(intervention.log);
                }
            }
        }
    }
    for (const auto value : {"0", "00025", "10000001", "4294967295", "4294967296", "+25", "-1", "nope", "\"25\"", "25 extra"}) {
        modsecurity::RulesSet rules;
        std::cout << "value=" << value << " load=" << rules.load((std::string("SecPcreMatchLimit ") + value + "\n").c_str()) << " configured=" << rules.m_pcreMatchLimit.m_value << '\n';
    }
    modsecurity::RulesSet mixed;
    std::cout << "mixed_case_load=" << mixed.load("sEcPcReMaTcHlImIt 25\n") << " configured=" << mixed.m_pcreMatchLimit.m_value << '\n';
}
