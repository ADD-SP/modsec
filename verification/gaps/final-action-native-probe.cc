#include <filesystem>
#include <fstream>
#include <iostream>
#include <string>

#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

namespace {

void run(const std::string &name, const std::string &fixture) {
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("local-syntax-probe");
    modsecurity::RulesSet rules;
    const int loaded = rules.load(fixture.c_str());
    std::cout << "case=" << name << " load=" << loaded
              << " parser_error=" << rules.m_parserError.str() << '\n';
    if (loaded < 0) return;

    modsecurity::Transaction transaction(&engine, &rules, nullptr);
    transaction.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    transaction.processURI("/", "POST", "1.1");
    const int phase_return = transaction.processRequestHeaders();
    std::cout << "case=" << name << " phase_return=" << phase_return << '\n';
    for (const auto &message : transaction.m_rulesMessages) {
        std::cout << "case=" << name << " rule=" << message.m_rule.m_ruleId
                  << " message=" << message.m_message << " tags=";
        for (const auto &tag : message.m_tags) std::cout << tag << ',';
        std::cout << '\n';
    }
}

std::string rule(bool continued) {
    const std::string prefix = continued
        ? "SecRule REQUEST_METHOD \\\n  \"@streq POST\" "
        : "SecRule REQUEST_METHOD \"@streq POST\" ";
    return prefix + "\"id:87651,phase:1,log,msg:'fruit-kiwi-marker',tag:'fruit-pear-marker'";
}

}  // namespace

int main() {
    for (const bool continued : {false, true}) {
        for (const bool final_lf : {false, true}) {
            std::string fixture = "SecRuleEngine On\n" + rule(continued);
            if (final_lf) fixture += '\n';
            const std::string name = std::string(continued ? "continued" : "single")
                + (final_lf ? "-lf" : "-no-lf");
            run(name, fixture);
        }
    }

    const auto dir = std::filesystem::temp_directory_path() / "modsec-final-action-probe";
    std::filesystem::create_directories(dir);
    {
        std::ofstream child(dir / "child.conf", std::ios::binary);
        child << "SecRuleEngine On\n" << rule(true);
    }
    {
        std::ofstream parent(dir / "parent.conf", std::ios::binary);
        parent << "Include " << (dir / "child.conf").string() << '\n';
    }
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("local-syntax-probe");
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri((dir / "parent.conf").c_str());
    std::cout << "case=include-continued-no-lf load=" << loaded
              << " parser_error=" << rules.m_parserError.str() << '\n';
    if (loaded >= 0) {
        modsecurity::Transaction transaction(&engine, &rules, nullptr);
        transaction.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        transaction.processURI("/", "POST", "1.1");
        const int phase_return = transaction.processRequestHeaders();
        std::cout << "case=include-continued-no-lf phase_return=" << phase_return << '\n';
        for (const auto &message : transaction.m_rulesMessages) {
            std::cout << "case=include-continued-no-lf rule=" << message.m_rule.m_ruleId
                      << " message=" << message.m_message << " tags=";
            for (const auto &tag : message.m_tags) std::cout << tag << ',';
            std::cout << '\n';
        }
    }
    std::filesystem::remove_all(dir);
}
