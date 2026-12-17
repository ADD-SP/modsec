#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <fstream>
#include <sstream>
#include <vector>
#include <utility>

int main(int argc, char **argv) {
    if (argc != 2 && argc != 3) return 2;
    std::ifstream input(argv[1]);
    if (!input) return 2;
    std::stringstream source;
    source << input.rdbuf();
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cerr << engine.whoAmI() << '\n';
    if (rules.load(source.str().c_str()) < 0) {
        std::cerr << rules.getParserError() << '\n';
        return 3;
    }
    using Fields = std::vector<std::pair<std::string, std::string>>;
    std::vector<Fields> rows = {
        {{"X-Fruit-Rambutan", "MaNgO"}, {"x-fruit-rambutan", "LiMe"}},
        {{"x-fruit-rambutan", "LiMe"}, {"X-Fruit-Rambutan", "MaNgO"}},
        {{"X-Fruit-Other", "X-Fruit-Rambutan"}},
        {{"X-Fruit-Rambutan", "PeAr"}},
        {{"X-Fruit-Rambutan", "MaNgO"}, {"X-Fruit-Rambutan", "LiMe"}},
        {},
        {{"X-Fruit-Rambutan", "MaNgO"}, {"x-fruit-rambutan", "LiMe"}},
    };
    rows.push_back({{"X-Fruit-Rambutan", ""}, {"x-fruit-rambutan", "pEaR"}, {"X-Fruit-Rambutan", ""}});
    if (argc == 3) {
        for (auto &fields : rows) for (auto &[name, value] : fields) {
            auto at = name.find("Rambutan");
            if (at != std::string::npos) name.replace(at, 8, "Papaya");
            at = name.find("rambutan");
            if (at != std::string::npos) name.replace(at, 8, "papaya");
        }
    }
    for (size_t row = 0; row < rows.size(); ++row) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        size_t seen = 0;
        auto emit = [&](int phase) {
            size_t index = 0;
            for (const auto &message : tx.m_rulesMessages) {
                if (index++ < seen) continue;
                std::cout << "OBS|" << row << '|' << phase << '|' << message.m_rule.m_ruleId
                          << '|' << message.m_data << '\n';
            }
            seen = tx.m_rulesMessages.size();
        };
        tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
        tx.processURI("/fruit-conformance", row == 6 ? "POST" : "GET", "HTTP/1.1");
        for (const auto &[name, value] : rows[row]) tx.addRequestHeader(name, value);
        tx.processRequestHeaders(); emit(1);
        tx.processRequestBody(); emit(2);
        tx.addResponseHeader("X-Fruit-Reply", "nectarine");
        tx.processResponseHeaders(200, "HTTP/1.1"); emit(3);
        tx.processResponseBody(); emit(4);
        tx.processLogging(); emit(5);
    }
}
