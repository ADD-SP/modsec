#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iomanip>
#include <iostream>

int main(int argc, char** argv) {
    if (argc != 2) {
        return 2;
    }
    modsecurity::ModSecurity ms;
    modsecurity::RulesSet rs;
    std::cout << "VERSION " << ms.whoAmI() << "\n";
    const int load = rs.loadFromUri(argv[1]);
    std::cout << "LOAD " << load << " ERROR " << std::quoted(rs.getParserError()) << "\n";
    if (load < 0) {
        return 0;
    }

    for (int index = 0; index < 2; ++index) {
        modsecurity::Transaction tx(&ms, &rs, nullptr);
        const int uri = tx.processURI("/quince", "PUT", "1.1");
        const int headers = tx.processRequestHeaders();
        const int body = tx.processRequestBody();
        std::cout << "TX " << index << " URI " << uri << " HEADERS " << headers
                  << " BODY " << body << "\n";
        for (const auto& record : tx.m_rulesMessages) {
            std::cout << "REC id=" << record.m_rule.m_ruleId
                      << " phase=" << record.getPhase() << " tags=";
            for (const auto& tag : record.m_tags) {
                std::cout << std::quoted(tag) << ',';
            }
            std::cout << "\n";
        }
    }
}
