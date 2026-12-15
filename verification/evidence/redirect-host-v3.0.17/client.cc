#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <iterator>
#include <string>
static void inspect(modsecurity::Transaction &tx, const char *stage) {
    modsecurity::ModSecurityIntervention it{};
    modsecurity::intervention::clean(&it);
    bool result = tx.intervention(&it);
    std::cout << "OBS stage=" << stage << " returned=" << result
      << " status=" << it.status << " disruptive=" << it.disruptive
      << " pause=" << it.pause << " url=" << (it.url ? std::quoted(std::string(it.url)) : std::quoted(std::string("<null>")))
      << " log=" << (it.log ? std::quoted(std::string(it.log)) : std::quoted(std::string("<null>"))) << "\n";
    modsecurity::intervention::free(&it);
    for (const auto &message : tx.m_rulesMessages) {
        std::cout << "MSG stage=" << stage << " rule=" << std::setprecision(17) << message.m_rule.m_ruleId
          << " phase=" << message.getPhase() << " disruptive=" << message.m_isDisruptive
          << " message=" << std::quoted(message.m_message) << " data=" << std::quoted(message.m_data) << "\n";
    }
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream in(argv[1]);
    if (!in) return 2;
    std::string config((std::istreambuf_iterator<char>(in)), std::istreambuf_iterator<char>());
    modsecurity::ModSecurity engine;
    std::cout << "RUNTIME " << engine.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded = rules.load(config.c_str());
    std::cout << "LOAD result=" << loaded << " error=" << std::quoted(rules.getParserError()) << "\n";
    if (loaded < 0) return 0;
    const char *methods[] = {"GET", "POST", "GET", "POST"};
    for (int n=0; n<4; ++n) {
        std::string id = "fruit-" + std::to_string(n);
        modsecurity::Transaction tx(&engine, &rules, id.c_str(), nullptr);
        std::cout << "TX index=" << n << " id=" << id << " uri=/fruit/apple method=" << methods[n] << "\n";
        int uri = tx.processURI("/fruit/apple", methods[n], "1.1");
        std::cout << "RETURN stage=uri value=" << uri << "\n";
        inspect(tx, "uri");
        int headers=tx.processRequestHeaders();
        std::cout << "RETURN stage=headers value=" << headers << "\n";
        inspect(tx, "headers");
        inspect(tx, "headers-second-read");
        int body=tx.processRequestBody();
        std::cout << "RETURN stage=body value=" << body << "\n";
        inspect(tx, "body");
    }
}
