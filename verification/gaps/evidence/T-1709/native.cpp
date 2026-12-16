#include <filesystem>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

static std::string hex(const std::string &s) {
    std::ostringstream out;
    for (unsigned char c : s) out << std::hex << std::setw(2) << std::setfill('0') << (int)c;
    return out.str();
}
static bool run(const std::string &name, const std::string &source, bool file,
                const std::filesystem::path &path) {
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("offline-t1709-probe");
    modsecurity::RulesSet rules;
    int loaded;
    if (file) {
        loaded = rules.loadFromUri(path.c_str());
    } else {
        loaded = rules.load(source.c_str());
    }
    std::cout << name << " mode=" << (file ? "file" : "memory") << " load=" << loaded;
    if (loaded < 0) {
        std::cout << "\n";
        return false;
    }
    bool okay = true;
    for (const char *method : {"PATCH", "GET", "PATCH"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        tx.processURI("/orchard", method, "1.1");
        const int rc = tx.processRequestHeaders();
        std::cout << " method=" << method << ":" << rc << ":" << tx.m_rulesMessages.size();
        if (std::string(method) == "PATCH") {
            if (tx.m_rulesMessages.size() != 1) okay = false;
            for (const auto &m : tx.m_rulesMessages) {
                std::cout << ":id=" << m.m_rule.m_ruleId << ":msghex=" << hex(m.m_message);
                if (m.m_rule.m_ruleId != 87421) okay = false;
            }
        } else if (!tx.m_rulesMessages.empty()) {
            okay = false;
        }
    }
    std::cout << "\n";
    return okay;
}
int main() {
    const std::vector<std::string> labels = {"quince-8!#2", "pomelo.note_6!", "rambutan"};
    const std::filesystem::path fixture_dir = "verification/gaps/evidence/T-1709/fixtures";
    std::filesystem::create_directories(fixture_dir);
    unsigned groups = 0;
    unsigned failures = 0;
    for (const std::string prefix : {"\n", "\r\n"}) {
        for (const std::string ending : {"", "\n", "\r\n"}) {
            for (const auto &label : labels) {
                const std::string name = "continued-" + label + "-p" + std::to_string(prefix.size()) + "-e" + std::to_string(ending.size());
                const std::string source = "SecRuleEngine On" + prefix +
                    std::string("SecRule REQUEST_METHOD ") + "\\" + prefix +
                    "  \"@streq PATCH\" \"id:87421,phase:1,pass,log,msg:'" + label + "\"" + ending;
                const auto fixture = fixture_dir / (name + ".conf");
                {
                    std::ofstream f(fixture, std::ios::binary);
                    f.write(source.data(), (std::streamsize)source.size());
                }
                for (bool file : {false, true}) {
                    ++groups;
                    if (!run(name, source, file, fixture)) ++failures;
                }
            }
        }
    }
    std::cerr << "groups=" << groups << " failures=" << failures << "\n";
    return failures == 0 ? 0 : 1;
}
