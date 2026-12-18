#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
#include <cstdlib>
static void delivery(void*, const void* p) {
    const auto& m = *static_cast<const modsecurity::RuleMessage*>(p);
    std::cout << "REF=" << m.m_reference << "\nMATCH=" << m.m_match
              << "\nSELECTED=" << m.m_data << "\nLOG=" << m.errorLog() << '\n';
}
int main(int argc, char** argv) {
    if (argc != 2 && argc != 3) return 1;
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    engine.setServerLogCb(delivery, modsecurity::RuleMessageLogProperty);
    std::ifstream input(argv[1]);
    if (!input) return 2;
    std::string row;
    while (std::getline(input, row)) {
        std::vector<std::string> fields;
        std::istringstream split(row);
        std::string field;
        while (std::getline(split, field, '\t')) fields.push_back(field);
        if (fields.size() != 5) return 3;
        std::string rule = "SecRuleEngine On\nSecRule " + fields[1]
            + " \"@contains guava\" \"id:266601,phase:1,"
            + fields[2] + ",log,t:none,msg:'garden label',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n";
        if (argc == 3) {
            rule = "SecRuleEngine On\nSecRule ARGS:leaf \"@contains mint\" \"id:266600,phase:1,pass,log,t:none\"\n" + rule
                + "SecRule ARGS:tail \"@contains sage\" \"id:266602,phase:1,pass,log,t:none\"\n";
        }
        modsecurity::RulesSet rules;
        int load = rules.load(rule.c_str());
        std::cout << "CASE=" << fields[0] << "\nRULE=" << rule
                  << "LOAD=" << load << " ERROR=" << rules.getParserError() << '\n';
        if (load < 0) return 4;
        for (int ordinal = 0; ordinal < 2; ++ordinal) {
            modsecurity::Transaction tx(&engine, &rules, nullptr);
            std::cout << "TX=" << ordinal << " URI=" << fields[3] << '\n';
            int uri = tx.processURI(fields[3].c_str(), "GET", "1.1");
            tx.addRequestHeader("Host", "garden.example");
            int headers = tx.processRequestHeaders();
            modsecurity::ModSecurityIntervention intervention{};
            bool intervened = tx.intervention(&intervention);
            std::cout << "STATUS=" << intervention.status << " DISRUPTIVE=" << intervention.disruptive << '\n';
            free(intervention.url);
            free(intervention.log);
            std::cout << "RETAINED=" << tx.m_rulesMessages.size() << '\n';
            for (const auto& message : tx.m_rulesMessages) {
                std::cout << "READBACK_REF=" << message.m_reference << " DATA=" << message.m_data
                          << '\n';
            }
            std::cout << "LOGGING=" << tx.processLogging() << '\n';
            std::cout << "RET=" << uri << ',' << headers << " INTERVENTION=" << intervened << '\n';
        }
    }
}
