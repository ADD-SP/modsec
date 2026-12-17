#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream config(argv[1], std::ios::binary), inputs(argv[2]);
    if (!config || !inputs) return 3;
    std::ostringstream buffer; buffer << config.rdbuf();
    const std::string bytes = buffer.str();
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "VERSION " << engine.whoAmI() << "\n";
    int loaded = rules.load(bytes.c_str(), argv[1]);
    std::cout << "LOAD " << loaded << " bytes=" << bytes.size() << " errors=" << rules.getParserError() << "\n";
    if (loaded < 0) return 4;
    std::string uri;
    size_t index = 0;
    while (std::getline(inputs, uri)) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "INPUT " << index << " GET " << uri << "\n";
        std::cout << "RETURN " << index << " connection " << tx.processConnection("127.0.0.1",15555,"127.0.0.1",8080) << "\n";
        std::cout << "RETURN " << index << " uri " << tx.processURI(uri.c_str(),"GET","1.1") << "\n";
        tx.addRequestHeader("Host", "fruit.invalid");
        size_t offset = 0;
        for (const std::string phase : {"headers", "body"}) {
            int result = phase == "headers" ? tx.processRequestHeaders() : tx.processRequestBody();
            std::cout << "RETURN " << index << " " << phase << " " << result << "\n";
            size_t n = 0;
            for (const auto &message : tx.m_rulesMessages) {
                if (n++ < offset) continue;
                std::cout << "RAW " << index << " " << phase << " " << message.log() << "\n";
                std::cout << "OBS\t" << index << "\t" << phase << "\t" << message.m_rule.m_ruleId << "\t" << message.m_message << "\t" << message.m_data << "\n";
            }
            offset = tx.m_rulesMessages.size();
        }
        ++index;
    }
}
