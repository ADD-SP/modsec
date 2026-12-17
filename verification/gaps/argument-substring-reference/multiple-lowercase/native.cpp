#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
static void delivery(void*, const void* p) {
    const auto& m = *static_cast<const modsecurity::RuleMessage*>(p);
    std::cout << "REF=" << m.m_reference << "\nMATCH=" << m.m_match
              << "\nSELECTED=" << m.m_data << "\nLOG=" << m.errorLog() << '\n';
}
int main(int argc, char** argv) {
    if (argc != 2) return 1;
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
        if (fields.size() < 4) return 3;
        std::string rule = "SecRuleEngine On\nSecRule " + fields[1]
            + " \"@contains guava\" \"id:260401,phase:1,pass,log,t:"
            + fields[2] + ",msg:'garden label',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n";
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
            std::cout << "RET=" << uri << ',' << headers << " INTERVENTION=" << intervened << '\n';
        }
    }
}
