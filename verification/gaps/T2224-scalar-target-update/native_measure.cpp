#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    const std::string root = argv[1];
    auto engine = std::make_unique<modsecurity::ModSecurity>();
    engine->setConnectorInformation("T2224 isolated conformance client");
    for (const auto &files : {std::pair<std::string, std::string>{"rules.conf", "cases.tsv"},
                              {"multimatch.conf", "multimatch-cases.tsv"}}) {
      auto rules = std::make_unique<modsecurity::RulesSet>();
      if (rules->loadFromUri((root + "/" + files.first).c_str()) < 0) {
        std::cout << "LOAD\t" << files.first << "\trejected\t" << rules->m_parserError.str() << "\n";
        continue;
      }
      std::cout << "LOAD\t" << files.first << "\taccepted\n";
      std::ifstream cases(root + "/" + files.second);
      std::string row;
      while (std::getline(cases, row)) {
        std::istringstream fields(row);
        std::string label, uri;
        std::getline(fields, label, '\t');
        std::getline(fields, uri);
        modsecurity::Transaction tx(engine.get(), rules.get(), nullptr);
        const int connection = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        const int request_uri = tx.processURI(uri.c_str(), "GET", "1.1");
        const int headers = tx.processRequestHeaders();
        const int body = tx.processRequestBody();
        std::cout << "CASE\t" << label << "\tURI=" << uri << "\tconnection=" << connection
                  << "\turi=" << request_uri << "\theaders=" << headers << "\tbody=" << body
                  << "\tcount=" << tx.m_rulesMessages.size() << "\n";
        for (const auto &message : tx.m_rulesMessages) {
            std::cout << "MESSAGE\t" << label << "\tid=" << message.m_rule.m_ruleId
                      << "\tmsg=" << message.m_message << "\tdata=" << message.m_data
                      << "\tver=" << message.m_rule.m_ver << "\trev=" << message.m_rule.m_rev << "\ttags=";
            bool first = true;
            for (const auto &tag : message.m_tags) {
                if (!first) std::cout << ',';
                std::cout << tag;
                first = false;
            }
            std::cout << "\n";
        }
      }
    }
}
