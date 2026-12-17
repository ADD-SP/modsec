#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream f(argv[1], std::ios::binary), inputs(argv[2]);
    if (!f || !inputs) return 3;
    std::ostringstream buffer; buffer << f.rdbuf(); auto bytes = buffer.str();
    modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
    std::cout << "VERSION " << engine.whoAmI() << "\n";
    int loaded = rules.load(bytes.c_str(), argv[1]);
    std::cout << "LOAD " << loaded << " bytes=" << bytes.size() << " error=" << rules.getParserError() << "\n";
    if (loaded < 0) return 4;
    std::string line; size_t i = 0;
    while (std::getline(inputs, line)) {
        auto tab = line.find('\t'); if (tab == std::string::npos) return 5;
        auto method = line.substr(0,tab), uri = line.substr(tab+1);
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        std::cout << "INPUT " << i << " " << method << " " << uri << "\n";
        std::cout << "RETURN " << i << " connection " << tx.processConnection("127.0.0.1",15436,"127.0.0.1",8080) << "\n";
        std::cout << "RETURN " << i << " uri " << tx.processURI(uri.c_str(),method.c_str(),"1.1") << "\n";
        tx.addRequestHeader("Host","fruit.invalid");
        size_t seen = 0;
        for (const auto phase : {"headers", "body"}) {
            int result = std::string(phase) == "headers" ? tx.processRequestHeaders() : tx.processRequestBody();
            std::cout << "RETURN " << i << " " << phase << " " << result << "\n";
            size_t n = 0;
            for (const auto &m : tx.m_rulesMessages) {
                if (n++ < seen) continue;
                std::cout << "RAW " << i << " " << phase << " " << m.log() << "\n";
                std::cout << "OBS\t" << i << "\t" << phase << "\t" << m.m_rule.m_ruleId << "\t" << m.m_message << "\t" << m.m_data << "\n";
            }
            seen = tx.m_rulesMessages.size();
        }
        ++i;
    }
}
